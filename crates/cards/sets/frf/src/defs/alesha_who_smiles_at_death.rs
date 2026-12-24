use crate::helpers::*;
use crate::ids::ALESHA_WHO_SMILES_AT_DEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Alesha, Who Smiles at Death: First strike
// Whenever Alesha attacks, you may pay {W/B}{W/B}. If you do, return target creature card with power 2 or less from your graveyard to the battlefield tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALESHA_WHO_SMILES_AT_DEATH, "Alesha, Who Smiles at Death", "{2}{R}", &["Human", "Warrior"], 3, 2)
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_card_in_your_graveyard().max_power(2))],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{W/B}{W/B}"), life: 0 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }.named("entered"),
                    // Rule 508.4: put onto the battlefield attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Alesha attacks, you may pay {W/B}{W/B}. If you do, return target creature card with power 2 or less from your graveyard to the battlefield tapped and attacking."),
    )
}
