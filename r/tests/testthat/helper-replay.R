# Test-only reader for the result stream of the Rust fixtures.
.names <- c("manning_discharge", "chezy_discharge", "critical_slope", "normal_depth",
  "chezy_normal_depth", "friction_slope", "gvf_slope", "standard_step_depth",
  "direct_step_length", "culvert_full_flow_loss", "culvert_outlet_control_headwater",
  "flow_area", "wetted_perimeter", "top_width", "hydraulic_radius", "centroid_depth",
  "froude_number", "critical_depth", "specific_energy", "alternate_depth", "specific_force",
  "sequent_depth", "jump_head_loss", "rectangular_weir_discharge", "v_notch_weir_discharge",
  "broad_crested_weir_discharge", "rectangular_weir_head", "culvert_full_flow_discharge",
  "culvert_outlet_control_discharge", "minimum_specific_energy", "energy_discharge",
  "max_discharge_at_energy", "profile_class", "standard_step_profile", "manning_roughness",
  "chezy_coefficient", "mean_boundary_shear_stress", "trapezoidal_weir_discharge",
  "trapezoidal_weir_head", "v_notch_weir_head")

from_bits <- function(text) {
  if (!grepl("^[0-9a-f]{16}$", text)) stop("Invalid f64 bits: ", text)
  pairs <- substring(text, seq(1, 15, 2), seq(2, 16, 2))
  readBin(rev(as.raw(strtoi(pairs, 16L))), "double", endian = "little")
}

to_bits <- function(x) {
  paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")
}

bit_list <- function(text) {
  if (identical(text, "-")) return(numeric(0))
  vapply(strsplit(text, ",", fixed = TRUE)[[1]], from_bits, numeric(1), USE.NAMES = FALSE)
}

replay_row <- function(id, precision, args) {
  name <- .names[id + 1L]
  a <- bit_list(args)
  prefix <- NULL
  reach <- NULL
  if (id %in% c(9L, 10L, 27L, 28L)) {
    prefix <- a[1:7]
    a <- a[-(1:7)]
  } else if (!(id %in% c(23:26, 37:39))) {
    prefix <- a[1:5]
    a <- a[-(1:5)]
  }
  if (name %in% c("standard_step_depth", "direct_step_length")) {
    reach <- a[1:5]
    a <- a[-(1:5)]
  }
  if (name == "standard_step_profile") {
    reach <- a[2:6]
    count <- a[7]
    if (length(a) != 7 + 2 * count) stop("Profile array length mismatch")
    a <- c(a[1], a[8:(7 + count)])
  }
  ricemathfluidchannel:::.fc_call(name, prefix, reach, a, precision == "f32")
}

replay_stream <- function(path) {
  lines <- readLines(path)
  report <- list(count = 0L, differences = character(0), end = NA_integer_, seen = character(0))
  for (line in lines) {
    if (!is.na(report$end)) stop("Row after END")
    if (grepl("^END [0-9]+$", line)) {
      report$end <- as.integer(sub("END ", "", line, fixed = TRUE))
      next
    }
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (length(f) < 7 || f[1] != "R") stop("Invalid R record")
    field <- if (length(f) >= 8) f[8] else ""
    id <- as.integer(f[3])
    got <- replay_row(id, f[2], f[5])
    # The result stream holds the profile code as a zero-based index; C gives 1 to 12.
    if (.names[id + 1L] == "profile_class" && got$status == 0L) got$value <- got$value - 1
    got_bits <- if (length(got$value)) {
      paste(vapply(got$value, to_bits, ""), collapse = ",")
    } else {
      "-"
    }
    got_field <- if (nzchar(got$field)) got$field else "-"
    if (got$status != as.integer(f[7]) || got_bits != f[6] || got_field != field) {
      report$differences <- c(report$differences,
        sprintf("%s %s %s: expected %s %s %s; got %d %s %s", f[2], .names[id + 1L], f[4],
                f[7], f[6], field, got$status, got_bits, got_field))
    }
    report$seen <- c(report$seen, paste(f[2], .names[id + 1L]))
    report$count <- report$count + 1L
  }
  if (is.na(report$end)) stop("Missing END")
  report
}
