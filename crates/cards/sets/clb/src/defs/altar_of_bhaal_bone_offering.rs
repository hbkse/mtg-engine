use crate::helpers::*;
use crate::ids::ALTAR_OF_BHAAL_BONE_OFFERING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Altar of Bhaal: {2}{B}, {T}, Exile a creature you control: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
// // Bone Offering: Create a tapped 4/1 black Skeleton creature token with menace. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALTAR_OF_BHAAL_BONE_OFFERING, "Altar of Bhaal", "{1}{B}")
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}"), Cost::Tap, Cost::ExileMatching(creatures_you_control())],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("{2}{B}, {T}, Exile a creature you control: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
    .with_adventure(
        CardDefinition::sorcery(ALTAR_OF_BHAAL_BONE_OFFERING, "Bone Offering", "{2}{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("clb", token_ids::SKELETON_4_1_BLACK), 1).tokens_tapped(),
            ),
    )
}
