use crate::helpers::*;
use crate::ids::AKOUM_FIREBIRD;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Akoum Firebird: Flying, haste
// This creature attacks each combat if able.
// Landfall — Whenever a land you control enters, you may pay {4}{R}{R}. If you do, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKOUM_FIREBIRD, "Akoum Firebird", "{2}{R}{R}", &["Phoenix"], 3, 3)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered_from_graveyard(
                landfall(),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{4}{R}{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may pay {4}{R}{R}. If you do, return this card from your graveyard to the battlefield."),
        )
}
