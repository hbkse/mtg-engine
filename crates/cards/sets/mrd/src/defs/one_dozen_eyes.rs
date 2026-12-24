use crate::helpers::*;
use crate::ids::ONE_DOZEN_EYES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// One Dozen Eyes: Choose one —
// • Create a 5/5 green Beast creature token.
// • Create five 1/1 green Insect creature tokens.
// Entwine {G}{G}{G} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ONE_DOZEN_EYES, "One Dozen Eyes", "{5}{G}")
        .with_ability(Ability::entwine("{G}{G}{G}"))
        .modal(vec![
            (
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token("Beast", &[Color::Green], &["Beast"], 5, 5),
                    1,
                ),
            ),
            (
                vec![],
                Effect::create_tokens(token("mrd", token_ids::INSECT_1_1_GREEN), 5),
            ),
        ])
}
