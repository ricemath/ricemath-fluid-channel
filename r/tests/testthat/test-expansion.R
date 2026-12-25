# Parabola, compound-section and sediment functions against the reference tables of tests/data/.
table_path <- function(name) {
  for (root in c("../../..", "../..", ".")) {
    p <- file.path(root, "tests", "data", name)
    if (file.exists(p)) return(p)
  }
  ""
}

read_table <- function(name) {
  path <- table_path(name)
  skip_if(path == "", paste("tests/data/", name, "is not on this machine"))
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")][-1]
  strsplit(lines, "\t", fixed = TRUE)
}

num <- function(x) if (x == "-") NA_real_ else as.numeric(x)

test_that("parabola and compound functions agree with the shapes table", {
  rows <- read_table("shapes.tsv")
  expect_equal(length(rows), 40)
  for (f in rows) {
    v <- vapply(f[-1], num, numeric(1), USE.NAMES = FALSE)
    o <- v[length(v)]
    section <- as.list(v[1:5])
    got <- switch(f[1],
      parabola_area = parabola_area(v[1], v[2]),
      parabola_wetted_perimeter = parabola_wetted_perimeter(v[1], v[2]),
      parabola_top_width = parabola_top_width(v[1], v[2]),
      parabola_hydraulic_radius = parabola_hydraulic_radius(v[1], v[2]),
      compound_flow_area = compound_flow_area(v[1], v[2], v[3], v[4], v[5], v[6]),
      compound_wetted_perimeter = compound_wetted_perimeter(v[1], v[2], v[3], v[4], v[5], v[6]),
      compound_top_width = compound_top_width(v[1], v[2], v[3], v[4], v[5], v[6]),
      compound_hydraulic_radius = compound_hydraulic_radius(v[1], v[2], v[3], v[4], v[5], v[6]),
      compound_conveyance_dcm = compound_conveyance_dcm(v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]),
      compound_conveyance_scm = compound_conveyance_scm(v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]),
      stop("unknown ", f[1]))
    expect_lte(abs(got - o), 1e-13 * abs(o))
  }
})

test_that("sediment functions agree with the sediment table", {
  rows <- read_table("sediment.tsv")
  expect_equal(length(rows), 24)
  for (f in rows) {
    v <- vapply(f[-1], num, numeric(1), USE.NAMES = FALSE)
    o <- v[8]
    got <- switch(f[1],
      shields_parameter = shields_parameter(v[1], v[3], v[4], v[5], v[6]),
      critical_shear_stress = critical_shear_stress(v[2], v[3], v[4], v[5], v[6]),
      bedload_mpm = bedload_mpm(v[1], v[2], v[3], v[4], v[5], v[6]),
      bedload_eb = bedload_eb(v[1], v[2], v[3], v[4], v[5], v[6], v[7]),
      stop("unknown ", f[1]))
    expect_lte(abs(got - o), 1e-13 * abs(o))
  }
})

test_that("a bad input of a new function gives an R error and R goes on", {
  err <- tryCatch(parabola_area(1, -1), error = function(e) e)
  expect_s3_class(err, "fluidchannel_error")
  expect_match(conditionMessage(err), "parabola_area")
  expect_error(bedload_eb(1, 0.047, 2650, 1000, 0, 9.81, 1e-6), class = "fluidchannel_error")
  expect_error(compound_flow_area(4, 1, 1, -1, 6, 1.5), class = "fluidchannel_error")
  expect_equal(parabola_area(1.5, 4), 16)
})
