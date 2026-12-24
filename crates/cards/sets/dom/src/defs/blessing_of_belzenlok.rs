use crate::ids::BLESSING_OF_BELZENLOK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blessing of Belzenlok: Target creature gets +2/+1 until end of turn. If it's legendary, it also gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLESSING_OF_BELZENLOK, "Blessing of Belzenlok", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 1),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().supertype(Supertype::Legendary),
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            ),
        ]),
    )
}
