# Helpers shared by the functions. Every number goes to the C library; nothing is computed here.

.section_kinds <- c(rectangular = 0, trapezoidal = 1, triangular = 2, circular = 3)
.barrel_kinds <- c(circular = 0, box = 1)

.kind_number <- function(kind, table, what) {
  if (is.character(kind) && length(kind) == 1L) {
    if (is.na(match(kind, names(table)))) {
      stop(sprintf("unknown %s kind '%s'", what, kind), call. = FALSE)
    }
    return(unname(table[[kind]]))
  }
  if (is.numeric(kind) && length(kind) == 1L) {
    return(as.numeric(kind))
  }
  stop(sprintf("%s kind must be one name or one number", what), call. = FALSE)
}

.field <- function(x, name) {
  value <- x[[name]]
  if (is.null(value)) 0 else as.numeric(value)
}

#' A rectangular section: width in metres.
section_rectangular <- function(width) {
  list(kind = "rectangular", width = width)
}

#' A trapezoidal section: bottom width and side slope (horizontal run per unit of rise).
section_trapezoidal <- function(bottom_width, side_slope) {
  list(kind = "trapezoidal", bottom_width = bottom_width, side_slope = side_slope)
}

#' A triangular section: side slope.
section_triangular <- function(side_slope) {
  list(kind = "triangular", side_slope = side_slope)
}

#' A circular section: diameter.
section_circular <- function(diameter) {
  list(kind = "circular", diameter = diameter)
}

#' A reach: discharge, Manning n, bed slope, Manning unit factor k, and g.
reach <- function(discharge, n, slope, k, g) {
  list(discharge = discharge, n = n, slope = slope, k = k, g = g)
}

#' A circular culvert barrel.
culvert_circular <- function(diameter, length, n, entrance_loss) {
  list(barrel = "circular", diameter = diameter, length = length, n = n,
       entrance_loss = entrance_loss)
}

#' A box culvert barrel.
culvert_box <- function(span, rise, length, n, entrance_loss) {
  list(barrel = "box", span = span, rise = rise, length = length, n = n,
       entrance_loss = entrance_loss)
}

.section_vector <- function(section) {
  if (!is.list(section)) stop("section must be a list made by a section_ function", call. = FALSE)
  c(.field(section, "width"), .field(section, "bottom_width"), .field(section, "side_slope"),
    .field(section, "diameter"), .kind_number(section$kind, .section_kinds, "section"))
}

.culvert_vector <- function(culvert) {
  if (!is.list(culvert)) stop("culvert must be a list made by a culvert_ function", call. = FALSE)
  c(.field(culvert, "diameter"), .field(culvert, "span"), .field(culvert, "rise"),
    .field(culvert, "length"), .field(culvert, "n"), .field(culvert, "entrance_loss"),
    .kind_number(culvert$barrel, .barrel_kinds, "barrel"))
}

.reach_vector <- function(reach) {
  if (!is.list(reach)) stop("reach must be a list made by reach()", call. = FALSE)
  c(.field(reach, "discharge"), .field(reach, "n"), .field(reach, "slope"), .field(reach, "k"),
    .field(reach, "g"))
}

# Low level call: returns list(status, value, field) and never stops R for a rejected input.
.fc_call <- function(name, prefix, reach, args, single) {
  .Call(C_fc_call, name, prefix, reach, as.numeric(args), isTRUE(single))
}

.fc_error <- function(name, status, kind, field, text = NULL) {
  structure(
    class = c("fluidchannel_error", "error", "condition"),
    list(
      message = if (is.null(text)) {
        sprintf("%s: %s (status %d%s)", name, kind, status,
                if (nzchar(field)) paste0(", field ", field) else "")
      } else {
        text
      },
      call = NULL, status = status, kind = kind, field = field
    )
  )
}

.fc_raise <- function(name, status, field) {
  kind <- .Call(C_fc_error_kind_name, as.integer(status %% 256L))
  stop(.fc_error(name, status, kind, field))
}

.fc_run <- function(name, prefix, reach, args, single) {
  answer <- .fc_call(name, prefix, reach, args, single)
  if (answer$status != 0L) .fc_raise(name, answer$status, answer$field)
  answer$value
}

#' Version text of the C library.
fluidchannel_version <- function() {
  .Call(C_fc_version)
}
