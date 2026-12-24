use crate::helpers::*;
use crate::ids::ULAMOG_THE_DEFILER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ulamog, the Defiler: When you cast this spell, target opponent exiles the top half of their library, rounded up.
// Ward—Sacrifice two permanents.
// Ulamog enters with a number of +1/+1 counters on it equal to the greatest mana value among cards in exile.
// Ulamog has annihilator X, where X is the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ULAMOG_THE_DEFILER, "Ulamog, the Defiler", "{10}", &["Eldrazi"], 7, 7)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::opponent()],
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Half {
                        of: Box::new(count(
                            ObjectFilter::card_in_library()
                                .owned_by(ControllerFilter::TargetPlayer(0)),
                        )),
                        round_up: true,
                    }),
                }),
            )
            .with_text("When you cast this spell, target opponent exiles the top half of their library, rounded up."),
        )
        .with_ability(Ability::ward_with(
            ResolutionCost::SacrificeSeveral {
                filter: ObjectFilter::permanent(),
                count: 2,
            },
            "Sacrifice two permanents.",
        ))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_exile()),
                what: Aggregate::GreatestManaValue,
            },
            condition: None,
        }))
        // Rule 702.86a, X counted as the ability resolves (608.2h).
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::DefendingPlayer,
                    filter: ObjectFilter::permanent(),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                },
            )
            .with_text("Annihilator X, where X is the number of +1/+1 counters on it. (Whenever this creature attacks, defending player sacrifices X permanents of their choice.)"),
        )
}
