use crate::helpers::*;
use crate::ids::CORPSE_TRADERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Corpse Traders: {2}{B}, Sacrifice a creature: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORPSE_TRADERS, "Corpse Traders", "{3}{B}", &["Human", "Rogue"], 3, 3)
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{B}"), Cost::SacrificeMatching(creatures_you_control())],
                vec![TargetSpec::opponent()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{2}{B}, Sacrifice a creature: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery."),
        )
}
