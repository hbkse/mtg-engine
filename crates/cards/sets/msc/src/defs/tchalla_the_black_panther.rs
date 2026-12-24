use crate::helpers::*;
use crate::ids::TCHALLA_THE_BLACK_PANTHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// T'Challa, the Black Panther: Whenever T'Challa enters or attacks, create a tapped Vibranium token. (It's an artifact with indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// Whenever you cast an artifact spell with mana value 4 or greater, put two +1/+1 counters on T'Challa.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TCHALLA_THE_BLACK_PANTHER,
        "T'Challa, the Black Panther",
        "{1}{G}{W}",
        &["Human", "Noble", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("msc", token_ids::VIBRANIUM), 1).tokens_tapped(),
        )
        .with_text("Whenever T'Challa enters or attacks, create a tapped Vibranium token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Artifact)
                    .min_mana_value(4),
            ),
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Whenever you cast an artifact spell with mana value 4 or greater, put two +1/+1 counters on T'Challa."),
    )
}
