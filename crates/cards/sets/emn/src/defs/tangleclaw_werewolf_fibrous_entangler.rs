use crate::helpers::*;
use crate::ids::TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tangleclaw Werewolf: This creature can block an additional creature each combat.
// {6}{G}: Transform this creature.
// // Fibrous Entangler: Vigilance
// This creature must be blocked if able.
// This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    let block_more = || {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::block_additional(1),
        })
    };
    CardDefinition::creature(
        TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER,
        "Tangleclaw Werewolf",
        "{2}{G}{G}",
        &["Werewolf", "Horror"],
        2,
        4,
    )
    .with_ability(block_more())
    .with_ability(transform_this_creature("{6}{G}"))
    .with_back_face(
        CardDefinition::creature(
            TANGLECLAW_WEREWOLF_FIBROUS_ENTANGLER,
            "Fibrous Entangler",
            "",
            &["Eldrazi", "Werewolf"],
            4,
            6,
        )
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::must_be_blocked_if_able(),
        }))
        .with_ability(block_more()),
    )
}
