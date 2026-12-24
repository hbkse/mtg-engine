use crate::ids::SURGE_OF_STRENGTH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surge of Strength: As an additional cost to cast this spell, discard a red or green card.
// Target creature gains trample and gets +X/+0 until end of turn, where X is that creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SURGE_OF_STRENGTH, "Surge of Strength", "{R}{G}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardMatching(
            ObjectFilter::card_in_hand()
                .color(Color::Red)
                .color(Color::Green),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
}
