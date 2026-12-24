use crate::ids::GENEROUS_REVIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Generous Revival: Return target creature card with mana value 3 or less from your graveyard to the battlefield with an additional +1/+1 counter on it.
// Flashback {4}{W}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GENEROUS_REVIVAL, "Generous Revival", "{2}{W}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(Creature)
                    .max_mana_value(3)
                    .you_control(),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            },
        )
        .with_ability(Ability::flashback("{4}{W}"))
}
