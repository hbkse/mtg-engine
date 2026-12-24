use crate::helpers::*;
use crate::ids::FRONTLINE_MEDIC;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frontline Medic: Battalion — Whenever this creature and at least two other creatures attack, creatures you control gain indestructible until end of turn.
// Sacrifice this creature: Counter target spell with {X} in its mana cost unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTLINE_MEDIC,
        "Frontline Medic",
        "{2}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(
            battalion(),
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Indestructible),
        )
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, creatures you control gain indestructible until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::spell().x_in_mana_cost())],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("Sacrifice this creature: Counter target spell with {X} in its mana cost unless its controller pays {3}."),
    )
}
