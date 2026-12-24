use crate::helpers::*;
use crate::ids::MILITIAS_PRIDE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Militia's Pride: Whenever a nontoken creature you control attacks, you may pay {W}. If you do, create a 1/1 white Kithkin Soldier creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MILITIAS_PRIDE, "Militia's Pride", "{1}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Kithkin"])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().token(false)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::CreateTokens {
                            player: PlayerRef::Controller,
                            token: Box::new(token("lrw", token_ids::KITHKIN_SOLDIER)),
                            count: 1.into(),
                            tapped: true,
                            counters: vec![],
                            attached_to: None,
                        }.named("created"),
                        // Rule 508.4: it enters attacking.
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a nontoken creature you control attacks, you may pay {W}. If you do, create a 1/1 white Kithkin Soldier creature token that's tapped and attacking."),
        )
}
