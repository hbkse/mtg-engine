use crate::helpers::*;
use crate::ids::BRINGER_OF_THE_GREEN_DAWN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bringer of the Green Dawn: You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
// Trample
// At the beginning of your upkeep, you may create a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINGER_OF_THE_GREEN_DAWN,
        "Bringer of the Green Dawn",
        "{7}{G}{G}",
        &["Bringer"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(bringer_cost())
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("5dn", token_ids::BEAST_3_3_GREEN),
                    1,
                )),
            },
        )
        .with_text(
            "At the beginning of your upkeep, you may create a 3/3 green Beast creature token.",
        ),
    )
}
