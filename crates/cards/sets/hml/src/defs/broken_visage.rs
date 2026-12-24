use crate::helpers::*;
use crate::ids::BROKEN_VISAGE;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Broken Visage: Destroy target nonartifact attacking creature. It can't be regenerated. Create a black Spirit creature token. Its power is equal to that creature's power and its toughness is equal to that creature's toughness. Sacrifice the token at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let of_target = |what| Amount::Quantity {
        of: Objects::Target(0),
        what,
    };
    CardDefinition::instant(BROKEN_VISAGE, "Broken Visage", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_type(Artifact).attacking(),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            // Rule 111.4: the effect defines the token; the creature's power
            // and toughness as it last existed (608.2h).
            Effect::sized_tokens_pt(
                CardDefinition::creature_token("Spirit", &[Color::Black], &["Spirit"], 0, 0),
                Amount::Fixed(1),
                of_target(Quantity::Power),
                of_target(Quantity::Toughness),
            )
            .named("created"),
            // Rule 603.7c.
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ]),
    )
}
