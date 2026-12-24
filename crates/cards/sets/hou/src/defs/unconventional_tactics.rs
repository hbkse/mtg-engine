use crate::helpers::*;
use crate::ids::UNCONVENTIONAL_TACTICS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unconventional Tactics: Target creature gets +3/+3 and gains flying until end of turn.
// Whenever a Zombie you control enters, you may pay {W}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNCONVENTIONAL_TACTICS, "Unconventional Tactics", "{2}{W}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 3),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::enters(ObjectFilter::permanent().subtype("Zombie").you_control()),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a Zombie you control enters, you may pay {W}. If you do, return this card from your graveyard to your hand."),
        )
}
