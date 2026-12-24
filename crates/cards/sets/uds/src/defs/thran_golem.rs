use crate::helpers::*;
use crate::ids::THRAN_GOLEM;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Thran Golem: As long as this creature is enchanted, it gets +2/+2 and has flying, first strike, and trample.
pub fn card() -> CardDefinition {
    let enchanted = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().enchanted(true),
    };
    let mut card = CardDefinition::creature(THRAN_GOLEM, "Thran Golem", "{5}", &["Golem"], 3, 3)
        .also_type(Artifact)
        .with_ability(self_static(
            enchanted(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ));
    for keyword in [Flying, FirstStrike, Trample] {
        card = card.with_ability(self_static(
            enchanted(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        ));
    }
    card
}
