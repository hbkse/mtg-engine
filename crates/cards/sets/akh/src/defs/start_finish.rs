use crate::helpers::*;
use crate::ids::START_FINISH;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Start // Finish
// Start ({2}{W}, Instant): Create two 1/1 white Warrior creature tokens with vigilance.
// Finish ({2}{B}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) As an additional cost to cast this spell, sacrifice a creature. Destroy target creature.
pub fn card() -> CardDefinition {
    let id = START_FINISH;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Start", "{2}{W}").spell(
            vec![],
            Effect::create_tokens(token("akh", token_ids::WARRIOR_1_1_WHITE_VIGILANCE), 2),
        ),
        CardDefinition::sorcery(id, "Finish", "{2}{B}")
            .with_ability(Ability::aftermath())
            .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
                creatures_you_control(),
            )))
            .spell(
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
    )
}
