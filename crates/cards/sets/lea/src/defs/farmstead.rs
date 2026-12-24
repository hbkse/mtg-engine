use crate::ids::FARMSTEAD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Farmstead: Enchant land
// Enchanted land has "At the beginning of your upkeep, you may pay {W}{W}. If you do, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FARMSTEAD,
        "Farmstead",
        "{W}{W}{W}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: ManaCost::parse("{W}{W}").unwrap(),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::gain_life(1))),
                    otherwise: None,
                },
            )
            .with_text(
                "At the beginning of your upkeep, you may pay {W}{W}. If you do, you gain 1 life.",
            ),
        ),
    }))
}
