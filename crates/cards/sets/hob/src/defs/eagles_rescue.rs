use crate::helpers::*;
use crate::ids::EAGLES_RESCUE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eagle's Rescue: Enchant creature
// Enchanted creature gets +2/+2 and has flying.
// {2}{W/U}{W/U}: Return this card from your graveyard to the battlefield attached to target creature you control with power 1 or less. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EAGLES_RESCUE,
        "Eagle's Rescue",
        "{2}{W/U}{W/U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(
        // Rule 303.4f: the effect says what the Aura enters attached to.
        from_graveyard(
            vec![mana("{2}{W/U}{W/U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().max_power(1),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: Some(Objects::Target(0)),
            },
            true,
        )
        .with_text("{2}{W/U}{W/U}: Return this card from your graveyard to the battlefield attached to target creature you control with power 1 or less. Activate only as a sorcery."),
    )
}
