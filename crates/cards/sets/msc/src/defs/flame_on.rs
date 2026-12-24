use crate::helpers::*;
use crate::ids::FLAME_ON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flame On!: Put X +1/+1 counters on target creature, where X is the number of noncreature, nonland cards in your graveyard. It gains flying until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_ON, "Flame On!", "{4}{R}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                    ),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
}
