use crate::ids::DEVOURING_GREED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Devouring Greed: As an additional cost to cast this spell, you may sacrifice any number of Spirits.
// Target player loses 2 life plus 2 life for each Spirit sacrificed this way. You gain that much life.
pub fn card() -> CardDefinition {
    let drained = || {
        Amount::Plus(
            Box::new(Amount::Scaled(
                Box::new(Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::Count,
                }),
                2,
            )),
            2,
        )
    };
    CardDefinition::sorcery(DEVOURING_GREED, "Devouring Greed", "{2}{B}{B}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            ObjectFilter::permanent().subtype("Spirit").you_control(),
            0,
        )))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: drained(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: drained(),
                },
            ]),
        )
}
