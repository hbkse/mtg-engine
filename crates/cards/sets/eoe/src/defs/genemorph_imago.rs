use crate::helpers::*;
use crate::ids::GENEMORPH_IMAGO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Genemorph Imago: Flying
// Landfall — Whenever a land you control enters, target creature has base power and toughness 3/3 until end of turn. If you control six or more lands, that creature has base power and toughness 6/6 until end of turn instead.
pub fn card() -> CardDefinition {
    let base = |n| {
        Effect::set_base_power_toughness(
            Objects::Target(0),
            Amount::Fixed(n),
            Amount::Fixed(n),
            true,
        )
    };
    CardDefinition::creature(
        GENEMORPH_IMAGO,
        "Genemorph Imago",
        "{G}{U}",
        &["Insect", "Druid"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature()],
            Effect::if_else(
                control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 6),
                base(6),
                base(3),
            ),
        )
        .with_text("Landfall — Whenever a land you control enters, target creature has base power and toughness 3/3 until end of turn. If you control six or more lands, that creature has base power and toughness 6/6 until end of turn instead."),
    )
}
