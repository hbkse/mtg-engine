use crate::helpers::*;
use crate::ids::SHARE_THE_SPOILS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Share the Spoils: When this enchantment enters and whenever an opponent loses the game, exile the top card of each player's library.
// During each player's turn, that player may play a land or cast a spell from among cards exiled with this enchantment, and they may spend mana as though it were mana of any color to cast that spell. When they do, exile the top card of their library.
pub fn card() -> CardDefinition {
    let exiled = || {
        ObjectFilter::card_in_exile()
            .for_any_player()
            .exiled_with_source()
    };
    let land_played = |who: Who| {
        EventFilter::new(EventKind::LandPlayed)
            .by(who)
            .with(EventPredicate::PlayedExiledWithSource)
    };
    let spell_cast = |who: Who| {
        EventFilter::cast(who, ObjectFilter::spell()).with(EventPredicate::PlayedExiledWithSource)
    };
    let not_yet = |event: EventFilter| {
        Condition::Not(Box::new(Condition::Happened {
            event,
            window: Window::ThisTurn,
        }))
    };
    CardDefinition::enchantment(SHARE_THE_SPOILS, "Share the Spoils", "{1}{R}")
        .with_ability(
            Ability::triggered(
                // Rule 104.2a: a two-player game ends as an opponent loses
                // it, so only entering ever triggers this.
                Trigger::this_enters(),
                vec![],
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("When this enchantment enters and whenever an opponent loses the game, exile the top card of each player's library."),
        )
        // Rule 601.3: one land or one spell each turn, for the active player
        // ("you" in the condition is the player who would play the card).
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: exiled(),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                not_yet(land_played(Who::You)),
                not_yet(spell_cast(Who::You)),
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }))
        // Rule 609.4b.
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::ActivePlayer,
            ability: Box::new(StaticAbility::spend_mana_as_though(None, None).for_spells(exiled())),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(land_played(Who::Any)),
                    Trigger::On(spell_cast(Who::Any)),
                ]),
                vec![],
                Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("When they do, exile the top card of their library."),
        )
}
