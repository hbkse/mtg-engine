use crate::helpers::*;
use crate::ids::CONVERSION_APPARATUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Conversion Apparatus: {T}: Add {C}.
// {3}, {T}: You get {E}{E}{E} (three energy counters).
// {T}, Pay {E}{E}{E}: Add three mana in any combination of colors.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONVERSION_APPARATUS, "Conversion Apparatus", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::energy(PlayerRef::Controller, 3),
            )
            .with_text("{3}, {T}: You get {E}{E}{E} (three energy counters)."),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayEnergy(3)],
            Effect::produce(ManaProduce::any_combination(Amount::Fixed(3))),
        ))
}
