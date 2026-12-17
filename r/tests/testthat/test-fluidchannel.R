test_that("every function agrees with the result stream of the Rust fixtures", {
  path <- Sys.getenv("RICEMATH_FLUID_CHANNEL_RESULTS")
  skip_if(path == "", "RICEMATH_FLUID_CHANNEL_RESULTS names the fixture results file")
  report <- replay_stream(path)
  expect_identical(head(report$differences, 10), character(0))
  expect_identical(report$count, report$end)
  for (name in .names) {
    for (precision in c("f64", "f32")) {
      expect_true(paste(precision, name) %in% report$seen, info = paste(precision, name))
    }
  }
})

test_that("every function of the header is exported", {
  exported <- getNamespaceExports("ricemathfluidchannel")
  expect_true(all(.names %in% exported))
})

test_that("a rectangular section gives the textbook area and a Manning flow", {
  section <- section_rectangular(width = 3)
  expect_equal(flow_area(section, depth = 1), 3)
  expect_equal(wetted_perimeter(section, depth = 1), 5)
  expect_equal(manning_discharge(section, 1, 0.013, 0.001, 1),
               3 * (3 / 5)^(2 / 3) * sqrt(0.001) / 0.013, tolerance = 1e-12)
  expect_equal(flow_area(section, depth = 1, single = TRUE), 3)
})

test_that("input the C library rejects gives an R error and R goes on", {
  section <- section_rectangular(width = -1)
  err <- tryCatch(flow_area(section, depth = 1), error = function(e) e)
  expect_s3_class(err, "fluidchannel_error")
  expect_gt(err$status, 0L)
  expect_match(conditionMessage(err), "flow_area")
  expect_error(flow_area(section_rectangular(width = 3), depth = NaN), class = "fluidchannel_error")
  expect_equal(flow_area(section_rectangular(width = 2), depth = 2), 4)
})

test_that("a malformed call stops with a plain R error", {
  expect_error(flow_area("round", 1), "section")
  expect_error(flow_area(list(kind = "oval"), 1), "unknown section kind")
  expect_error(flow_area(list(kind = 1.5, width = 1), 1), "bad section")
  expect_error(culvert_full_flow_loss(list(barrel = "square"), 1, 1, 9.81), "unknown barrel kind")
})

test_that("a profile returns one depth for each station", {
  section <- section_rectangular(width = 3)
  profile <- standard_step_profile(section, reach(2.5, 0.03, 0.001, 1, 9.81), 1.0,
                                   c(10, 20, 30))
  expect_length(profile, 3)
  expect_error(standard_step_profile(section, reach(2.5, 0.03, 0.001, 1, 9.81), 1.0, numeric(0)))
})

test_that("the C library version is a text", {
  expect_type(fluidchannel_version(), "character")
})
