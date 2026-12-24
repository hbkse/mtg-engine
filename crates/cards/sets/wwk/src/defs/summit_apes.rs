use crate::helpers::*;
use crate::ids::SUMMIT_APES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Summit Apes: As long as you control a Mountain, this creature has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUMMIT_APES, "Summit Apes", "{3}{G}", &["Ape"], 5, 2).with_ability(
        Ability::as_long_as(
            you_control_one(ObjectFilter::permanent().subtype("Mountain")),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Menace)),
            },
        ),
    )
}
