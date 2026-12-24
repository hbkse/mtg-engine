use crate::helpers::{cost, food_ability, token};
use crate::ids::KROVOD_HAUNCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Krovod Haunch: Equipped creature gets +2/+0.
// {2}, {T}, Sacrifice this Equipment: You gain 3 life.
// When this Equipment is put into a graveyard from the battlefield, you may pay {1}{W}. If you do, create two 1/1 white Dog creature tokens.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(KROVOD_HAUNCH, "Krovod Haunch", "{W}", "{2}")
        .with_subtypes(&["Food", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(food_ability("Equipment"))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("mkm", token_ids::DOG_1_1_WHITE),
                        2,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("When this Equipment is put into a graveyard from the battlefield, you may pay {1}{W}. If you do, create two 1/1 white Dog creature tokens."),
        )
}
