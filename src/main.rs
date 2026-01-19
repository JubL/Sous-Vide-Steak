// As this algorithm works on temperature differences,
// it makes no difference whether it works on temperatures
// in Kelvin or in Celsius.

// steak conditions (user input)
const INITIAL_CONDITION: f64 = 4.; // in degree Celsius
const BOUNDARY_CONDITION: f64 = 65.; // in degree Celsius
const STEAK_SIZE: f64 = 5.; // in cm

// material constants (user input)
const THERMAL_CONDUCTIVITY: f64 = 0.5; // thermal conductivity in Watt/m/K // source: https://doi.org/10.1081/JFP-100002191
const DENSITY: f64 = 960.; // density in kg/m³ // source: FAO/INFOODS Density Database 2.0
const SPECIFIC_HEAT_CAPACITY: f64 = 3490.; // specific heat capacity in J/(kg K) // source: https://www.cae.tntech.edu/~jbiernacki/CHE%204410%202016/Thermal%20Properties%20of%20Foods.pdf
const THERMAL_DIFFUSIVITY: f64 = THERMAL_CONDUCTIVITY/(DENSITY*SPECIFIC_HEAT_CAPACITY); // thermal diffusivity in m²/s

// numerical constants
//const TIME_STEP: f64 = 1.49; // in s
const TEMPERATURE_ARRAY_LEN: usize = 68;
const CELL_SIZE: f64 = STEAK_SIZE / 100. / TEMPERATURE_ARRAY_LEN as f64; // in m
const CFL: f64 = 0.4; // should be less than 0.5 for numerical reasons

fn calc_dt() -> f64
{
    let dt_max: f64 = CFL * CELL_SIZE * CELL_SIZE / THERMAL_DIFFUSIVITY;

    dt_max
}

fn thermal_conduction(temp: &[f64; TEMPERATURE_ARRAY_LEN], buffer: &mut [f64; TEMPERATURE_ARRAY_LEN-2])
{
    for (i, item) in buffer.iter_mut().enumerate()
    {
        *item = temp[i+1] + CFL * (temp[i+2] - 2. * temp[i+1] + temp[i]);
    }
}

fn main() {
    let time_step: f64 = calc_dt();

    // temperature arrays
    let mut temperature: [f64; TEMPERATURE_ARRAY_LEN] = [INITIAL_CONDITION; TEMPERATURE_ARRAY_LEN];
    temperature[0] = BOUNDARY_CONDITION;
    temperature[TEMPERATURE_ARRAY_LEN-1] = BOUNDARY_CONDITION;
    let mut temporary_temperature: [f64; TEMPERATURE_ARRAY_LEN-2] = [0.; TEMPERATURE_ARRAY_LEN-2];

    let center_cell: usize = TEMPERATURE_ARRAY_LEN / 2;

    let mut time = 0.;
    while temperature[center_cell] < BOUNDARY_CONDITION - 0.3
    {
        thermal_conduction(&temperature, &mut temporary_temperature);
        temperature[1..TEMPERATURE_ARRAY_LEN-1].clone_from_slice(&temporary_temperature);
        time += time_step;
    }

    println!("A {} cm thick steak needs {:.0} minutes to be done with sous-vide at a temperature of {}.", STEAK_SIZE, time/60., BOUNDARY_CONDITION);
}
