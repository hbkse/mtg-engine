use crate::helpers::*;
use crate::ids::INSPIRED_SKYPAINTER_MAESTROS_GIFT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Inspired Skypainter: Flying
// When this creature enters and whenever one or more creature tokens you control deal combat damage to a player, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Maestro's Gift: Create a token that's a copy of target creature you control. That token gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRED_SKYPAINTER_MAESTROS_GIFT,
        "Inspired Skypainter",
        "{U}{R}",
        &["Lizard", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                // Rules 510.2 / 603.2c: once for the player, for all the
                // damage dealt to them at the same time.
                Trigger::On(
                    EventFilter::new(EventKind::RecipientDealtDamage)
                        .by(Who::Any)
                        .with(EventPredicate::Combat(true))
                        .source(creatures_you_control().token(true)),
                ),
            ]),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("When this creature enters and whenever one or more creature tokens you control deal combat damage to a player, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(
            INSPIRED_SKYPAINTER_MAESTROS_GIFT,
            "Maestro's Gift",
            "{3}{U}{R}",
        )
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                token_copy(Objects::Target(0), Default::default()).named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            ]),
        ),
    )
}
