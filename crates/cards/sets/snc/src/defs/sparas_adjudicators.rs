use crate::helpers::*;
use crate::ids::SPARAS_ADJUDICATORS;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;

// Spara's Adjudicators: When this creature enters, target creature an opponent controls can't attack or block until your next turn.
// {2}, Exile this card from your hand: Target land gains "{T}: Add {G}, {W}, or {U}" until this card is cast from exile. You may cast this card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARAS_ADJUDICATORS,
        "Spara's Adjudicators",
        "{2}{G}{W}{U}",
        &["Cat", "Citizen"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                Objects::Target(0),
                Restriction::CantAttackOrBlock,
            ))),
        )
        .with_text("When this creature enters, target creature an opponent controls can't attack or block until your next turn."),
    )
    .with_ability(exile_from_hand_land_mana([Green, White, Blue]))
}
