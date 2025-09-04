# Industrial Production Optimization using Julia
# Optimize production scheduling for multiple products

using JuMP
using GLPK
using DataFrames

"""
Solve a production planning problem for a manufacturing facility
Maximize profit while respecting capacity constraints
"""
function production_optimization()
    # Define products and their properties
    products = ["Steel_A", "Steel_B", "Steel_C", "Steel_D"]
    profit_per_unit = [120, 150, 100, 200]  # $/unit
    production_time = [2.0, 3.0, 1.5, 4.0]   # hours/unit
    material_usage = [100, 150, 80, 180]     # kg/unit
    
    # Constraints
    max_time = 160  # hours per week
    max_material = 5000  # kg per week
    min_production = [10, 5, 15, 0]  # minimum units per product
    max_production = [50, 40, 60, 30]  # maximum units per product
    
    # Create optimization model
    model = Model(GLPK.Optimizer)
    
    # Decision variables: production quantity for each product
    @variable(model, min_production[i] <= x[i in 1:4] <= max_production[i])
    
    # Objective: maximize total profit
    @objective(model, Max, sum(profit_per_unit[i] * x[i] for i in 1:4))
    
    # Constraints
    @constraint(model, time_constraint, 
                sum(production_time[i] * x[i] for i in 1:4) <= max_time)
    @constraint(model, material_constraint, 
                sum(material_usage[i] * x[i] for i in 1:4) <= max_material)
    
    # Solve the optimization problem
    optimize!(model)
    
    # Extract results
    if termination_status(model) == MOI.OPTIMAL
        println("🎯 Optimal Solution Found!")
        println("=" ^ 50)
        
        results = DataFrame(
            Product = products,
            Units = [value(x[i]) for i in 1:4],
            Profit = [value(x[i]) * profit_per_unit[i] for i in 1:4],
            Time_Used = [value(x[i]) * production_time[i] for i in 1:4],
            Material_Used = [value(x[i]) * material_usage[i] for i in 1:4]
        )
        
        println(results)
        println("=" ^ 50)
        println("Total Profit: \$$(objective_value(model))")
        println("Total Time Used: $(sum(results.Time_Used)) hours")
        println("Total Material Used: $(sum(results.Material_Used)) kg")
        println("Time Utilization: $(100 * sum(results.Time_Used) / max_time)%")
        println("Material Utilization: $(100 * sum(results.Material_Used) / max_material)%")
        
        return results
    else
        println("❌ No optimal solution found")
        return nothing
    end
end

"""
Simulate demand uncertainty and solve robust optimization
"""
function robust_production_planning(n_scenarios=100)
    # Generate demand scenarios
    Random.seed!(42)
    
    base_demand = [30, 25, 40, 15]
    demand_std = [5, 4, 8, 3]
    
    scenarios = []
    for _ in 1:n_scenarios
        scenario = base_demand .+ randn(4) .* demand_std
        push!(scenarios, max.(scenario, 0))  # Ensure non-negative demand
    end
    
    println("\n📊 Robust Production Planning")
    println("Analyzing $(n_scenarios) demand scenarios...")
    
    # Calculate statistics
    mean_demand = mean(scenarios)
    worst_case = minimum.(scenarios...)
    best_case = maximum.(scenarios...)
    
    println("\nDemand Statistics:")
    products = ["Steel_A", "Steel_B", "Steel_C", "Steel_D"]
    for i in 1:4
        println("$(products[i]): Mean=$(round(mean_demand[i], digits=1)), " *
                "Range=[$(round(worst_case[i], digits=1)), " *
                "$(round(best_case[i], digits=1))]")
    end
    
    return scenarios
end

# Run the optimization
println("🏭 Industrial Production Optimization")
println("=" ^ 50)

# Basic optimization
results = production_optimization()

# Robust planning analysis
println("\n")
scenarios = robust_production_planning(100)

println("\n✅ Analysis Complete!")