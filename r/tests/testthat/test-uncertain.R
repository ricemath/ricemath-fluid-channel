# Scenarios of tests/features/fluidchannel_r.feature. The offline S3 class "fcu" below stands in
# for a caller's number package: it has accessors and the operators +, - and * only.

registry <- new.env()
registry$sd <- numeric()
registry$rho <- list()

fcu_var <- function(nom, sd, id) {
  registry$sd[[id]] <- sd
  structure(list(nom = nom, g = stats::setNames(1, id)), class = "fcu")
}
fcu_cov <- function(a, b) {
  ids <- union(names(a$g), names(b$g))
  total <- 0
  for (i in names(a$g)) {
    for (j in names(b$g)) {
      sij <- if (i == j) registry$sd[[i]]^2 else {
        key <- paste(sort(c(i, j)), collapse = "|")
        r <- registry$rho[[key]]
        if (is.null(r)) 0 else r * registry$sd[[i]] * registry$sd[[j]]
      }
      total <- total + a$g[[i]] * b$g[[j]] * sij
    }
  }
  total
}
fcu_g <- function(x) if (inherits(x, "fcu")) x$g else numeric()
fcu_n <- function(x) if (inherits(x, "fcu")) x$nom else x
Ops.fcu <- function(e1, e2) {
  combine <- function(a, b, fa, fb) {
    ids <- union(names(a), names(b))
    out <- stats::setNames(numeric(length(ids)), ids)
    for (i in names(a)) out[[i]] <- out[[i]] + fa * a[[i]]
    for (i in names(b)) out[[i]] <- out[[i]] + fb * b[[i]]
    out
  }
  na <- fcu_n(e1); nb <- fcu_n(e2); ga <- fcu_g(e1); gb <- fcu_g(e2)
  switch(.Generic,
    "+" = structure(list(nom = na + nb, g = combine(ga, gb, 1, 1)), class = "fcu"),
    "-" = structure(list(nom = na - nb, g = combine(ga, gb, 1, -1)), class = "fcu"),
    "*" = structure(list(nom = na * nb, g = combine(ga, gb, nb, na)), class = "fcu"),
    stop("operator not supported"))
}
registerS3method("Ops", "fcu", Ops.fcu)
registerS3method("fc_nominal", "fcu", function(x) x$nom, envir = asNamespace("ricemathfluidchannel"))
registerS3method("fc_std_dev", "fcu", function(x) sqrt(fcu_cov(x, x)),
                 envir = asNamespace("ricemathfluidchannel"))
registerS3method("fc_covariance", "fcu", function(x, y) fcu_cov(x, y),
                 envir = asNamespace("ricemathfluidchannel"))

# A class whose deviation is whatever the test says, to reach the checks of the package.
registerS3method("fc_nominal", "fcubad", function(x) x$nom, envir = asNamespace("ricemathfluidchannel"))
registerS3method("fc_std_dev", "fcubad", function(x) x$sd, envir = asNamespace("ricemathfluidchannel"))

repo_file <- function(path) {
  dir <- normalizePath(getwd())
  repeat {
    if (file.exists(file.path(dir, "docs", "uncertainty-scope.md"))) return(file.path(dir, path))
    if (dirname(dir) == dir) return(NA_character_)
    dir <- dirname(dir)
  }
}

reference_section <- function(kind, p1, p2) {
  switch(kind,
    rect = section_rectangular(p1), trap = section_trapezoidal(p1, p2),
    tri = section_triangular(p1), circ = section_circular(p1))
}

# Scenario: Plain R compatibility
test_that("plain calls keep their results and add no Imports entry", {
  section <- section_rectangular(3)
  expect_identical(flow_area(section, 1), 3)
  expect_identical(flow_area(section, 1, single = TRUE), 3)
  expect_identical(wetted_perimeter(section, 1), 5)
  err <- tryCatch(flow_area(section_rectangular(-1), 1), error = function(e) e)
  expect_s3_class(err, "fluidchannel_error")
  expect_false(any(grepl("^Imports:", readLines(system.file("DESCRIPTION",
    package = "ricemathfluidchannel")))))
  expect_false("fcu" %in% class(flow_area(section, 1)))
})

# Scenario: Mixed R arguments
test_that("uncertain arguments agree with the reference table", {
  path <- repo_file("tests/data/uncertain_reference.tsv")
  skip_if(is.na(path), "the repository reference file is not near the tests")
  rows <- readLines(path)
  rows <- rows[!startsWith(rows, "#")]
  checked <- 0
  for (row in rows) {
    f <- strsplit(row, "\t")[[1]]
    if (length(f) != 9L) next
    v <- as.numeric(f[3:9])
    plain_section <- reference_section(f[2], v[1], v[2])
    fun <- get(f[1], envir = asNamespace("ricemathfluidchannel"))
    depth <- fcu_var(v[3], 0.01, "depth")
    p1 <- fcu_var(v[1], 0.02, "p1")
    p2 <- fcu_var(v[2], 0.03, "p2")
    section <- switch(f[2],
      rect = section_rectangular(p1), trap = section_trapezoidal(p1, p2),
      tri = section_triangular(p1), circ = section_circular(p1))
    r <- suppressWarnings(fun(section, depth))
    expect_identical(r$nom, fun(plain_section, v[3]), info = row)
    expect_equal(r$nom, v[7], tolerance = 1e-9, info = row)
    expect_equal(unname(r$g[["depth"]]), v[6], tolerance = 1e-9, info = row)
    expect_equal(unname(r$g[["p1"]]), v[4], tolerance = 1e-9, info = row)
    if (f[2] == "trap") expect_equal(unname(r$g[["p2"]]), v[5], tolerance = 1e-9, info = row)
    exact <- fun(plain_section, fcu_var(v[3], 0, "exact"))
    expect_identical(exact$nom, fun(plain_section, v[3]))
    expect_equal(sqrt(fcu_cov(exact, exact)), 0)
    checked <- checked + 1
  }
  expect_gt(checked, 20)
})

test_that("any scalar argument is replaced in its position", {
  section <- section_rectangular(3)
  q <- fcu_var(2, 0.1, "q")
  r <- specific_energy(section, 0.8, q, 9.81)
  expect_identical(r$nom, specific_energy(section, 0.8, 2, 9.81))
  g <- fcu_var(9.81, 0.01, "g")
  r <- specific_energy(section, 0.8, 2, g)
  expect_identical(r$nom, specific_energy(section, 0.8, 2, 9.81))
  expect_true(unname(r$g[["g"]]) < 0)
  c1 <- culvert_circular(diameter = fcu_var(1, 0.01, "d"), length = 20, n = 0.012,
                         entrance_loss = 0.5)
  r <- culvert_full_flow_loss(c1, 1, 1, 9.81)
  expect_identical(r$nom, culvert_full_flow_loss(culvert_circular(1, 20, 0.012, 0.5), 1, 1, 9.81))
  expect_equal(names(r$g), "d")
  rch <- reach(discharge = 2, n = 0.013, slope = fcu_var(0.001, 1e-5, "s"), k = 1, g = 9.81)
  r <- standard_step_depth(section, rch, 0.8, 5)
  expect_identical(r$nom, standard_step_depth(section, reach(2, 0.013, 0.001, 1, 9.81), 0.8, 5))
  expect_equal(names(r$g), "s")
})

# Scenario: R correlation survives calls
test_that("a shared uncertain input keeps its correlation between calls", {
  section <- section_rectangular(3)
  u <- fcu_var(0.8, 0.05, "u")
  a <- flow_area(section, u)
  b <- flow_area(section, u)
  expect_equal(sqrt(fcu_cov(a - b, a - b)), 0)
  w <- top_width(section, u) * 0 + hydraulic_radius(section, u)
  d <- hydraulic_radius(section, u) - flow_area(section, u)
  expected <- abs(unname(hydraulic_radius(section, u)$g[["u"]]) - unname(a$g[["u"]])) * 0.05
  expect_equal(sqrt(fcu_cov(d, d)), expected, tolerance = 1e-12)
  x <- fcu_var(3, 0.1, "x")
  y <- fcu_var(0.8, 0.05, "y")
  registry$rho[["x|y"]] <- 0.5
  corr <- ricemathfluidchannel:::.correlation(list(x, y), c(0.1, 0.05))
  expect_equal(corr, c(1, 0.5, 0.5, 1))
  r <- flow_area(section_rectangular(x), y)
  expect_equal(unname(r$g[["x"]]), 0.8)
  expect_equal(unname(r$g[["y"]]), 3)
  expect_null(ricemathfluidchannel:::.correlation(list(fcu_var(1, 1, "p"), fcu_var(1, 1, "q")),
                                                  c(1, 1)))
})

# Scenario: R near limit
test_that("a near limit input gives a classed warning and the full result", {
  section <- section_rectangular(3)
  depth <- fcu_var(0.5, 0.3, "depth")
  w <- NULL
  r <- withCallingHandlers(flow_area(section, depth), warning = function(cnd) {
    w <<- cnd
    invokeRestart("muffleWarning")
  })
  expect_s3_class(w, "near_limit")
  expect_identical(w$input, "depth")
  expect_match(conditionMessage(w), "depth")
  expect_identical(r$nom, 1.5)
  expect_equal(unname(r$g[["depth"]]), 3)
  expect_no_warning(flow_area(section, fcu_var(0.5, 0.01, "depth2")))
})

# Scenario: R unavailable outputs
test_that("an unavailable output raises the binding error naming the input", {
  section <- section_rectangular(3)
  yc <- critical_depth(section, 2, 9.81)
  err <- tryCatch(
    suppressWarnings(alternate_depth(section, fcu_var(yc, 0.001, "depth"), 2, 9.81)),
    error = function(e) e)
  expect_s3_class(err, "fluidchannel_error")
  expect_match(conditionMessage(err), "alternate_depth")
  expect_match(conditionMessage(err), "no_value")
  err <- tryCatch(flow_area(section, fcu_var(-1, 0.1, "depth")), error = function(e) e)
  expect_s3_class(err, "fluidchannel_error")
})

# Scenario: R rejected arguments
test_that("bad deviations and batch arrays are rejected", {
  section <- section_rectangular(3)
  for (bad in c(-1, Inf, NaN)) {
    err <- tryCatch(flow_area(section, structure(list(nom = 0.5, sd = bad), class = "fcubad")), error = function(e) e)
    expect_s3_class(err, "fluidchannel_error")
    expect_match(conditionMessage(err), "std_dev")
  }
  stations <- list(fcu_var(1, 0.1, "s1"), fcu_var(2, 0.1, "s2"))
  err <- tryCatch(standard_step_profile(section, reach(2, 0.013, 0.001, 1, 9.81), 0.8, stations),
                  error = function(e) e)
  expect_s3_class(err, "fluidchannel_type_error")
  array <- structure(list(nom = c(0.5, 0.6), g = c(a = 1)), class = "fcu")
  err <- tryCatch(flow_area(section, array), error = function(e) e)
  expect_s3_class(err, "fluidchannel_type_error")
  expect_match(conditionMessage(err), "batch")
  err <- tryCatch(profile_class(section, fcu_var(0.5, 0.1, "d"), 2, 0.013, 0.001, 1, 9.81),
                  error = function(e) e)
  expect_s3_class(err, "fluidchannel_type_error")
})

# Scenario: R user examples
test_that("the README shows the plain call first and an uncertainty section later", {
  path <- repo_file("r/README.md")
  skip_if(is.na(path), "the repository README is not near the tests")
  text <- paste(readLines(path), collapse = "\n")
  first <- regexpr("## Uncertain numbers", text, fixed = TRUE)
  expect_gt(first, 0)
  expect_false(grepl("uncertain|std_dev", substr(text, 1, first - 1), ignore.case = TRUE))
  expect_match(text, "plain calls above do not change", fixed = TRUE)
  expect_match(substr(text, first, nchar(text)), "flow_area(section, 0.5)", fixed = TRUE)
})

# Scenario: Final binding acceptance
test_that("every in-scope function that the package exports has an uncertain call", {
  path <- repo_file("docs/uncertainty-scope.md")
  skip_if(is.na(path), "the scope file is not near the tests")
  rows <- grep("\\| in scope \\|", readLines(path), value = TRUE)
  names <- sub("^\\| `[a-z_]+/([a-z_0-9]+)`.*$", "\\1", rows)
  exported <- getNamespaceExports("ricemathfluidchannel")
  present <- intersect(names, exported)
  expect_gt(length(present), 30)
  missing <- setdiff(present, ricemathfluidchannel:::.propagating)
  expect_identical(missing, character(0))
})
