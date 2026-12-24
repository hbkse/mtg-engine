use crate::ids::CHILLERPILLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chillerpillar: {4}{S}{S}: Monstrosity 2. (If this creature isn't monstrous, put two +1/+1 counters on it and it becomes monstrous. {S} can be paid with one mana from a snow source.)
// As long as this creature is monstrous, it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHILLERPILLAR, "Chillerpillar", "{3}{U}", &["Insect"], 3, 3)
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::monstrosity(2, "{4}{S}{S}"))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().monstrous(true),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}
