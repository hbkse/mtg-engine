use crate::helpers::*;
use crate::ids::DEADEYE_PLUNDERERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deadeye Plunderers: This creature gets +1/+1 for each artifact you control.
// {2}{U}{B}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_PLUNDERERS,
        "Deadeye Plunderers",
        "{3}{U}{B}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: artifacts_you_control(),
        toughness: artifacts_you_control(),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{B}")],
            vec![],
            Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
        )
        .with_text("{2}{U}{B}: Create a Treasure token."),
    )
}
