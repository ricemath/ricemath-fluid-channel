# Uncertain-number arguments through the C _propagate entry points.
#
# A caller-supplied S3 class gives its numbers through the generics fc_nominal() and fc_std_dev()
# and has the arithmetic operators +, - and *. The package never imports a number package. A call
# with such an argument asks C for the value and the gradient, then builds
#   value + sum(gradient[i] * (x[i] - nominal(x[i])))
# with the operators of the caller. A class may add fc_covariance(x, y) to give correlations.

#' Nominal value of an uncertain object: NULL for an object that is not uncertain.
fc_nominal <- function(x) UseMethod("fc_nominal")
fc_nominal.default <- function(x) NULL

#' Standard deviation of an uncertain object.
fc_std_dev <- function(x) UseMethod("fc_std_dev")
fc_std_dev.default <- function(x) NULL

#' Covariance of two uncertain objects: NULL when the class does not know it.
fc_covariance <- function(x, y) UseMethod("fc_covariance")
fc_covariance.default <- function(x, y) NULL

.not_uncertain <- structure(list(), class = "fluidchannel_not_uncertain")

# Cheap test of the plain path: an object, or a list that holds an object.
.has_object <- function(x) {
  if (is.object(x)) return(TRUE)
  if (is.list(x)) {
    for (element in x) if (is.object(element)) return(TRUE)
  }
  FALSE
}

.is_uncertain <- function(x) is.object(x) && !is.null(fc_nominal(x))

.type_error <- function(message) {
  stop(structure(class = c("fluidchannel_type_error", "error", "condition"),
                 list(message = message, call = NULL)))
}

.reject_batch <- function(args) {
  for (key in names(args)) {
    x <- args[[key]]
    if (key %in% c("section", "culvert", "reach")) next
    batch <- FALSE
    if (.is_uncertain(x)) {
      batch <- length(fc_nominal(x)) != 1L
    } else if (is.list(x) || (length(x) > 1L && is.object(x))) {
      batch <- any(vapply(x, .is_uncertain, NA))
    }
    if (batch) {
      .type_error(sprintf("%s: uncertain element in a batch array: arrays take plain numbers", key))
    }
  }
}

.slot_names <- function(key, x) {
  if (key == "section") {
    if (!is.list(x)) stop("section must be a list made by a section_ function", call. = FALSE)
    kind <- .kind_number(x$kind, .section_kinds, "section")
    fields <- switch(as.character(kind),
      "0" = c("width", ""), "1" = c("bottom_width", "side_slope"),
      "2" = c("side_slope", ""), "3" = c("diameter", ""),
      stop(sprintf("unknown section kind '%s'", kind), call. = FALSE))
    fields
  } else if (key == "culvert") {
    if (!is.list(x)) stop("culvert must be a list made by a culvert_ function", call. = FALSE)
    kind <- .kind_number(x$barrel, .barrel_kinds, "barrel")
    c(if (kind == 1) c("span", "rise") else c("diameter", ""), "length", "n", "entrance_loss")
  } else if (key == "reach") {
    if (!is.list(x)) stop("reach must be a list made by reach()", call. = FALSE)
    c("discharge", "n", "slope", "k", "g")
  } else {
    key
  }
}

.nominal_of <- function(x) {
  nominal <- if (is.object(x)) fc_nominal(x) else NULL
  as.numeric(if (is.null(nominal)) x else nominal)
}

.deviation_of <- function(x, label) {
  if (!.is_uncertain(x)) return(0)
  value <- fc_std_dev(x)
  if (!is.numeric(value) || length(value) != 1L || !is.finite(value) || value < 0) {
    stop(.fc_error(label, 1L, "invalid_input", "std_dev",
                   sprintf("%s: std_dev must be finite and not negative (input %s)", label, label)))
  }
  as.numeric(value)
}

.correlation <- function(values, deviations) {
  size <- length(values)
  matrix <- diag(1, size)
  found <- FALSE
  for (i in seq_len(size)) {
    for (j in seq_len(i - 1L)) {
      a <- values[[i]]
      b <- values[[j]]
      if (!(.is_uncertain(a) && .is_uncertain(b))) next
      if (identical(a, b)) {
        value <- 1
      } else if (deviations[i] > 0 && deviations[j] > 0) {
        covariance <- fc_covariance(a, b)
        if (is.null(covariance)) next
        value <- as.numeric(covariance) / (deviations[i] * deviations[j])
      } else {
        next
      }
      matrix[i, j] <- matrix[j, i] <- value
      found <- found || value != 0
    }
  }
  if (found) as.numeric(matrix) else NULL
}

.fc_uncertain <- function(name, args, single) {
  .reject_batch(args)
  labels <- character()
  values <- list()
  plain <- list()
  scalars <- numeric()
  for (key in names(args)) {
    x <- args[[key]]
    fields <- .slot_names(key, x)
    if (key %in% c("section", "culvert", "reach")) {
      copy <- x
      for (f in fields) {
        if (!nzchar(f)) {
          labels <- c(labels, "")
          values[[length(values) + 1L]] <- 0
          next
        }
        raw <- x[[f]]
        labels <- c(labels, f)
        values[[length(values) + 1L]] <- if (is.null(raw)) 0 else raw
        copy[[f]] <- if (is.null(raw)) 0 else .nominal_of(raw)
      }
      plain[[key]] <- copy
    } else {
      labels <- c(labels, key)
      values[[length(values) + 1L]] <- x
      scalars <- c(scalars, .nominal_of(x))
    }
  }
  flags <- vapply(values, .is_uncertain, NA)
  if (!any(flags)) return(.not_uncertain)
  if (!(name %in% .propagating)) {
    .type_error(sprintf("%s takes plain numbers: it has no uncertain-number call", name))
  }
  deviations <- numeric(length(values))
  for (i in seq_along(values)) {
    if (flags[i]) deviations[i] <- .deviation_of(values[[i]], labels[i])
  }
  corr <- .correlation(values, deviations)
  prefix <- NULL
  if (!is.null(plain$section)) prefix <- .section_vector(plain$section)
  if (!is.null(plain$culvert)) prefix <- .culvert_vector(plain$culvert)
  reach <- if (!is.null(plain$reach)) .reach_vector(plain$reach) else NULL
  answer <- .Call(C_fc_propagate, name, prefix, reach, scalars, deviations, corr, isTRUE(single))
  if (answer$status != 0L) .fc_raise(name, answer$status, answer$field)
  kind <- answer$note %% 256L
  position <- answer$note %/% 256L
  label <- if (position >= 1L && position <= length(labels) && nzchar(labels[position])) {
    labels[position]
  } else {
    NULL
  }
  if (kind == 2L) {
    reason <- paste("unavailable:", .Call(C_fc_note_text, answer$note))
    field <- if (is.null(label)) "value" else label
    condition <- .fc_error(name, 3L, "unavailable", field,
                           sprintf("%s: %s (field %s)", name, reason, field))
    condition$reasons <- stats::setNames(list(reason), "value")
    stop(condition)
  }
  if (kind == 1L) {
    input <- if (is.null(label)) "of the call" else label
    warning(structure(
      class = c("near_limit", "fluidchannel_near_limit", "warning", "condition"),
      list(message = sprintf("%s: near_limit at input %s", name, input), call = NULL,
           input = label)
    ))
  }
  result <- answer$value
  for (i in seq_along(values)) {
    if (flags[i]) result <- result + answer$grad[i] * (values[[i]] - .nominal_of(values[[i]]))
  }
  result
}
