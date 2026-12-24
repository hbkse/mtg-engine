use crate::helpers::*;
use crate::ids::RADAGAST_WIZARD_OF_WILDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Radagast, Wizard of Wilds: Ward {1}
// Beasts and Birds you control have ward {1}.
// Whenever you cast a spell with mana value 5 or greater, choose one —
// • Create a 3/3 green Beast creature token.
// • Create a 2/2 blue Bird creature token with flying.
pub fn card() -> CardDefinition {
    let typed = |t: &str| ObjectFilter::permanent().subtype(t);
    CardDefinition::creature(
        RADAGAST_WIZARD_OF_WILDS,
        "Radagast, Wizard of Wilds",
        "{2}{G}{U}",
        &["Avatar", "Wizard"],
        3,
        5,
    )
    .legendary()
    .with_ability(Ability::ward("{1}", 0))
    // One instance, for a permanent that's both too.
    .with_ability(have(
        ObjectFilter::permanent()
            .you_control()
            .any_of(vec![typed("Beast"), typed("Bird")]),
        Ability::ward("{1}", 0),
    ))
    .with_ability(
        Ability::triggered_modal(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("ltc", token_ids::BEAST_3_3_GREEN), 1),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("ltc", token_ids::BIRD_2_2_BLUE_FLYING), 1),
                ),
            ],
            false,
        )
        .with_text("Whenever you cast a spell with mana value 5 or greater, choose one —\n• Create a 3/3 green Beast creature token.\n• Create a 2/2 blue Bird creature token with flying."),
    )
}
