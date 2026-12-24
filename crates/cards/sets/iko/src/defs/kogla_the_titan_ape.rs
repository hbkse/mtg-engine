use crate::helpers::*;
use crate::ids::KOGLA_THE_TITAN_APE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kogla, the Titan Ape: When Kogla enters, it fights up to one target creature you don't control.
// Whenever Kogla attacks, destroy target artifact or enchantment defending player controls.
// {1}{G}: Return target Human you control to its owner's hand. Kogla gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOGLA_THE_TITAN_APE, "Kogla, the Titan Ape", "{3}{G}{G}{G}", &["Ape"], 7, 6)
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::object(opponents_creature()).optional()],
        Effect::Fight { a: Objects::This, b: Objects::Target(0) },
    )
    .with_text("When Kogla enters, it fights up to one target creature you don't control."))
    .with_ability(Ability::triggered(
        Trigger::this_attacks(),
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]).opponent_controls())],
        Effect::Destroy(Objects::Target(0)),
    )
    .with_text("Whenever Kogla attacks, destroy target artifact or enchantment defending player controls."))
    .with_ability(Ability::activated(
        vec![mana("{1}{G}")],
        vec![TargetSpec::object(ObjectFilter::permanent().you_control().subtype("Human"))],
        Effect::seq(vec![Effect::ReturnToHand(Objects::Target(0)), Effect::gain_keyword(Objects::This, Keyword::Indestructible)]),
    )
    .with_text("{1}{G}: Return target Human you control to its owner's hand. Kogla gains indestructible until end of turn."))
}
