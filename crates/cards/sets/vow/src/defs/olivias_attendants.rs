use crate::helpers::*;
use crate::ids::OLIVIAS_ATTENDANTS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Olivia's Attendants: Menace
// Whenever this creature deals damage, create that many Blood tokens.
// {2}{R}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLIVIAS_ATTENDANTS,
        "Olivia's Attendants",
        "{4}{R}{R}",
        &["Vampire"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("vow", token_ids::BLOOD),
                Amount::EventAmount,
            ),
        )
        .with_text("Whenever this creature deals damage, create that many Blood tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{2}{R}: This creature deals 1 damage to any target."),
    )
}
