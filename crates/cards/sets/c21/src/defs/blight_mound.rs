use crate::helpers::*;
use crate::ids::BLIGHT_MOUND;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blight Mound: Attacking Pests you control get +1/+0 and have menace.
// Whenever a nontoken creature you control dies, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    let attacking_pests = || {
        ObjectFilter::permanent()
            .subtype("Pest")
            .you_control()
            .attacking()
    };
    CardDefinition::enchantment(BLIGHT_MOUND, "Blight Mound", "{2}{B}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: attacking_pests(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::grant(attacking_pests(), Keyword::Menace))
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().token(false)),
                vec![],
                Effect::create_tokens(
                    token("stx", token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES),
                    1,
                ),
            )
            .with_text("Whenever a nontoken creature you control dies, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
        )
}
