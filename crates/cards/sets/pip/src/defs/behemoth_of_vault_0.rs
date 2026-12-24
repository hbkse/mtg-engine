use crate::helpers::*;
use crate::ids::BEHEMOTH_OF_VAULT_0;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Behemoth of Vault 0: Trample
// When this creature enters, you get {E}{E}{E}{E} (four energy counters).
// When this creature dies, you may pay an amount of {E} equal to target nonland permanent's mana value. When you do, destroy that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEHEMOTH_OF_VAULT_0, "Behemoth of Vault 0", "{6}", &["Robot"], 6, 6)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::when_enters(Effect::energy(PlayerRef::Controller, 4)).with_text("When this creature enters, you get {E}{E}{E}{E} (four energy counters)."))
.with_ability(
    Ability::triggered(
        Trigger::this_dies(),
        vec![TargetSpec::object(nonland_permanent())],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Energy {
                amount: Amount::Quantity { of: Objects::Target(0), what: Quantity::ManaValue },
            },
            // Rule 603.12: a reflexive trigger with no target of its own.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![],
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            })),
            otherwise: None,
        },
    )
    .with_text("When this creature dies, you may pay an amount of {E} equal to target nonland permanent's mana value. When you do, destroy that permanent."),
)
}
