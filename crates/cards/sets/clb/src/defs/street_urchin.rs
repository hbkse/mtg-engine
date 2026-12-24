use crate::helpers::*;
use crate::ids::STREET_URCHIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Street Urchin: Commander creatures you own have "{1}, Sacrifice another creature or an artifact: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    background(STREET_URCHIN, "Street Urchin", "{1}{R}").with_ability(commander_creatures_have(
        Ability::activated(
            vec![
                mana("{1}"),
                // "Another" is about the creature only.
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature().other(),
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                ])),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}, Sacrifice another creature or an artifact: This creature deals 1 damage to any target."),
    ))
}
