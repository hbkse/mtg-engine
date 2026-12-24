use crate::helpers::*;
use crate::ids::NAZGUL_BATTLE_MACE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Nazgûl Battle-Mace: Equipped creature has menace, deathtouch, annihilator 1, and "Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control unless that player pays 3 life." (Whenever a creature with annihilator 1 attacks, defending player sacrifices a permanent of their choice.)
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(NAZGUL_BATTLE_MACE, "Nazgûl Battle-Mace", "{5}", "{3}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Deathtouch))
        .with_ability(have(ObjectFilter::attached(), Ability::annihilator(1)))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().opponent_controls().token(false)),
                vec![],
                // Rule 118.12a.
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(3),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::put_onto_battlefield(Objects::Triggering))),
                },
            )
            .with_text("Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control unless that player pays 3 life."),
        ))
}
