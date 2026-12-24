use crate::helpers::*;
use crate::ids::JAYA_FIERY_NEGOTIATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jaya, Fiery Negotiator: +1: Create a 1/1 red Monk creature token with prowess.
// −1: Exile the top two cards of your library. Choose one of them. You may play that card this turn.
// −2: Choose target creature an opponent controls. Whenever you attack this turn, Jaya deals damage equal to the number of attacking creatures to that creature.
// −8: You get an emblem with "Whenever you cast a red instant or sorcery spell, copy it twice. You may choose new targets for the copies."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JAYA_FIERY_NEGOTIATOR,
        "Jaya, Fiery Negotiator",
        "{2}{R}{R}",
        "Jaya",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("dmu", token_ids::MONK_1_1_RED), 1),
        )
        .with_text("+1: Create a 1/1 red Monk creature token with prowess."),
    )
    .with_ability(
        Ability::loyalty(-1, vec![], may_play_top(2, Some(1), PlayUntil::EndOfTurn))
            .with_text("−1: Exile the top two cards of your library. Choose one of them. You may play that card this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature().opponent_controls()],
            // Rule 603.7c.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::attack(Who::You, 1))),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::creature().attacking()),
                },
            ),
        )
        .with_text("−2: Choose target creature an opponent controls. Whenever you attack this turn, Jaya deals damage equal to the number of attacking creatures to that creature."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::you_cast(instant_or_sorcery_spell().color(Color::Red)),
                    vec![],
                    Effect::copy_spell(Objects::Triggering).times(2),
                )
                .with_text("Whenever you cast a red instant or sorcery spell, copy it twice. You may choose new targets for the copies.")],
            },
        )
        .with_text("−8: You get an emblem with \"Whenever you cast a red instant or sorcery spell, copy it twice. You may choose new targets for the copies.\""),
    )
}
