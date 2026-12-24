use crate::helpers::*;
use crate::ids::CHARISMA_BOBBLEHEAD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Charisma Bobblehead: {T}: Add one mana of any color.
// {4}, {T}: Create X 1/1 white Soldier creature tokens, where X is the number of Bobbleheads you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    CardDefinition::artifact(CHARISMA_BOBBLEHEAD, "Charisma Bobblehead", "{3}").with_subtypes(&["Bobblehead"]).with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
.with_ability(
    Ability::activated_sorcery(
        vec![mana("{4}"), Cost::Tap],
        vec![],
        Effect::create_tokens_for(PlayerRef::Controller, token("pip", token_ids::SOLDIER_1_1_WHITE), bobbleheads),
    )
    .with_text("{4}, {T}: Create X 1/1 white Soldier creature tokens, where X is the number of Bobbleheads you control. Activate only as a sorcery."),
)
}
