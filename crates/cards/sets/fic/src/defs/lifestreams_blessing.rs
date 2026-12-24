use crate::helpers::*;
use crate::ids::LIFESTREAMS_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lifestream's Blessing: Draw X cards, where X is the greatest power among creatures you controlled as you cast this spell. If this spell was cast from exile, you gain twice X life.
// Foretell {4}{G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    // Rule 601.2i: determined once, as the spell is cast (ruling).
    let x = || {
        Amount::WhenCast(Box::new(Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::GreatestPower,
        }))
    };
    CardDefinition::instant(LIFESTREAMS_BLESSING, "Lifestream's Blessing", "{4}{G}{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: x(),
                },
                Effect::when(
                    // Rule 601.2a: the zone it was cast from.
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::spell().cast_from(FilterZone::Exile),
                    },
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Scaled(Box::new(x()), 2),
                    },
                ),
            ]),
        )
        .with_ability(Ability::foretell("{4}{G}"))
}
