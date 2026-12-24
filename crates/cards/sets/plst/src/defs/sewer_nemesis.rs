use crate::helpers::*;
use crate::ids::SEWER_NEMESIS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Sewer Nemesis: As this creature enters, choose a player.
// Sewer Nemesis's power and toughness are each equal to the number of cards in the chosen player's graveyard.
// Whenever the chosen player casts a spell, that player mills a card.
pub fn card() -> CardDefinition {
    let graveyard =
        || count(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ChosenPlayer));
    CardDefinition::creature(SEWER_NEMESIS, "Sewer Nemesis", "{3}{B}", &["Horror"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Player))
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: graveyard(),
                toughness: graveyard(),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::cast(Who::Any, ObjectFilter::spell())
                        .with(EventPredicate::PlayerIs(PlayerRef::ChosenPlayer)),
                ),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever the chosen player casts a spell, that player mills a card."),
        )
}
