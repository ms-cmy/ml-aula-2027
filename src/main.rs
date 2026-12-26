fn mse(x_hat: &Vec<f32>, y: &Vec<f32>) -> Result<f32, &'static str> {
    todo!()
}

fn rmse(x_hat: &Vec<f32>, y: &Vec<f32>) -> Result<f32, &'static str> {
    let vec_length = x_hat.len();
    let y_vec_length = y.len();
    if vec_length != y_vec_length {
        return Err("erro");
    }
    let mse = x_hat
        .iter()
        .zip(y.iter())
        .map(|(x_hat, y)| (x_hat - y).powi(2))
        .sum::<f32>()
        / (vec_length as f32);
    return Ok(mse.sqrt());
}

fn main() -> Result<(), &'static str> {
    let x_vec = vec![1.0, 2.0, 3.0];
    let y_vec = vec![1.0, 2.0, 4.0];

    let res = rmse(&x_vec, &y_vec)?;
    println!("{:?}", res);
    Ok(())
}
