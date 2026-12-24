use crate::helpers::*;
use crate::ids::CYCLONE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Cyclone: At the beginning of your upkeep, put a wind counter on this enchantment, then sacrifice this enchantment unless you pay {G} for each wind counter on it. If you pay, this enchantment deals damage equal to the number of wind counters on it to each creature and each player.
pub fn card() -> CardDefinition {
    let wind = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("wind")),
    };
    CardDefinition::enchantment(CYCLONE, "Cyclone", "{2}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("wind"), 1),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Times {
                        cost: Box::new(ResolutionCost::Mana {
                            mana: cost("{G}"),
                            life: 0,
                        }),
                        times: wind(),
                    },
                    then: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Several(vec![
                            DamageTo::Each(ObjectFilter::creature()),
                            DamageTo::Players(PlayerRef::EachPlayer),
                        ]),
                        amount: wind(),
                    })),
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, put a wind counter on this enchantment, then sacrifice this enchantment unless you pay {G} for each wind counter on it. If you pay, this enchantment deals damage equal to the number of wind counters on it to each creature and each player."),
    )
}
