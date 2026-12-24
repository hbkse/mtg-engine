use crate::ids::BREECHES_BRAZEN_PLUNDERER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Breeches, Brazen Plunderer: Menace
// Whenever one or more Pirates you control deal damage to your opponents, exile the top card of each of those opponents' libraries. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BREECHES_BRAZEN_PLUNDERER,
        "Breeches, Brazen Plunderer",
        "{3}{R}",
        &["Goblin", "Pirate"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Menace, mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        // Any damage, not only combat damage. One opponent, so once for the
        // damage Pirates deal at the same time (603.2c).
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Opponent, None)
                    .source(ObjectFilter::permanent().subtype("Pirate").you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                // Rule 609.4b: any color, so not for {C} costs.
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever one or more Pirates you control deal damage to your opponents, exile the top card of each of those opponents' libraries. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells."),
    )
}
