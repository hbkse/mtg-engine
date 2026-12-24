use crate::ids::KLAW_MASTER_OF_SOUND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Klaw, Master of Sound: Deathtouch
// Whenever you play a card from exile, Klaw gains indestructible until end of turn.
// Whenever Klaw deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play it for as long as it remains exiled. Mana of any type can be spent to cast a spell this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KLAW_MASTER_OF_SOUND,
        "Klaw, Master of Sound",
        "{2}{B}",
        &["Elemental", "Rogue", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .from(FilterZone::Exile),
                ),
                // Rules 701.18b / 108.2: a card, so not a copy of one.
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .cast_from(FilterZone::Exile)
                        .represented_by_card(),
                ),
            ]),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Whenever you play a card from exile, Klaw gains indestructible until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Looking at it first is part of exiling it face down: whoever may play
                // it may look at it.
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_mana: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever Klaw deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play it for as long as it remains exiled. Mana of any type can be spent to cast a spell this way."),
    )
}
