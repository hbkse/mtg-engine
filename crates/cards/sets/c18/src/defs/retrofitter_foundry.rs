use crate::helpers::*;
use crate::ids::RETROFITTER_FOUNDRY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Retrofitter Foundry: {3}: Untap this artifact.
// {2}, {T}: Create a 1/1 colorless Servo artifact creature token.
// {1}, {T}, Sacrifice a Servo: Create a 1/1 colorless Thopter artifact creature token with flying.
// {T}, Sacrifice a Thopter: Create a 4/4 colorless Construct artifact creature token.
pub fn card() -> CardDefinition {
    let sacrifice =
        |subtype: &str| Cost::SacrificeMatching(ObjectFilter::permanent().subtype(subtype));
    let create = |id| Effect::create_tokens(token("c18", id), 1);
    CardDefinition::artifact(RETROFITTER_FOUNDRY, "Retrofitter Foundry", "{1}")
        .with_ability(Ability::activated(vec![mana("{3}")], vec![], Effect::Untap(Objects::This)).with_text("{3}: Untap this artifact."))
        .with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], create(token_ids::SERVO)).with_text("{2}, {T}: Create a 1/1 colorless Servo artifact creature token."))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, sacrifice("Servo")],
                vec![],
                create(token_ids::THOPTER_1_1_COLORLESS),
            ).with_text("{1}, {T}, Sacrifice a Servo: Create a 1/1 colorless Thopter artifact creature token with flying."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, sacrifice("Thopter")],
                vec![],
                create(token_ids::CONSTRUCT_4_4_COLORLESS_ARTIFACT),
            ).with_text("{T}, Sacrifice a Thopter: Create a 4/4 colorless Construct artifact creature token."),
        )
}
