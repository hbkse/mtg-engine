use crate::helpers::*;
use crate::ids::MINDMELTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mindmelter: Devoid (This card has no color.)
// This creature can't be blocked.
// {3}{C}: Target opponent exiles a card from their hand. Activate only as a sorcery. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDMELTER, "Mindmelter", "{1}{U}{B}", &["Eldrazi", "Drone"], 2, 2)
        .devoid()
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(
            activated(
                vec![mana("{3}{C}")],
                vec![TargetSpec::opponent()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                true,
                false,
                None,
            )
            .with_text("{3}{C}: Target opponent exiles a card from their hand. Activate only as a sorcery. ({C} represents colorless mana.)"),
        )
}
