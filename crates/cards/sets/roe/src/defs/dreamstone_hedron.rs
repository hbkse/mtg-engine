use crate::helpers::*;
use crate::ids::DREAMSTONE_HEDRON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Dreamstone Hedron: {T}: Add {C}{C}{C}.
// {3}, {T}, Sacrifice this artifact: Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DREAMSTONE_HEDRON, "Dreamstone Hedron", "{6}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
            ManaType::Colorless,
            ManaType::Colorless,
        ]))))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(3),
            )
            .with_text("{3}, {T}, Sacrifice this artifact: Draw three cards."),
        )
}
