use crate::ids::CURSE_OF_HOSPITALITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Hospitality: Enchant player
// Creatures attacking enchanted player have trample.
// Whenever a creature deals combat damage to enchanted player, that player exiles the top card of their library. Until end of turn, that creature's controller may play that card and they may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_HOSPITALITY,
        "Curse of Hospitality",
        "{2}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    // Rules 508.1b / 702.5d.
    .with_ability(Ability::grant(
        ObjectFilter::creature().attacking_player(ControllerFilter::EnchantedPlayer),
        Keyword::Trample,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer))
                    .with(EventPredicate::Combat(true))
                    .source(ObjectFilter::creature()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EnchantedPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        player: Some(PlayerRef::ControllerOf(That::Triggering)),
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever a creature deals combat damage to enchanted player, that player exiles the top card of their library. Until end of turn, that creature's controller may play that card and they may spend mana as though it were mana of any color to cast that spell."),
    )
}
