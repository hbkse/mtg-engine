use crate::ids::TAKENOS_CAVALRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Takeno's Cavalry: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// {T}: This creature deals 1 damage to target attacking or blocking Spirit.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAKENOS_CAVALRY,
        "Takeno's Cavalry",
        "{3}{W}",
        &["Human", "Samurai", "Archer"],
        1,
        1,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Spirit").any_of(vec![
                    ObjectFilter::permanent().attacking(),
                    ObjectFilter::permanent().is_blocking(),
                ]),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target attacking or blocking Spirit."),
    )
}
