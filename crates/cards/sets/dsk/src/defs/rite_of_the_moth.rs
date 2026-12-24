use crate::helpers::*;
use crate::ids::RITE_OF_THE_MOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Rite of the Moth: Return target creature card from your graveyard to the battlefield with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
// Flashback {3}{W}{W}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITE_OF_THE_MOTH, "Rite of the Moth", "{1}{W}{B}{B}")
        .with_ability(Ability::flashback("{3}{W}{W}{B}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
            },
        )
}
