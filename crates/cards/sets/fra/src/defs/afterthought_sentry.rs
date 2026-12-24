use crate::helpers::*;
use crate::ids::AFTERTHOUGHT_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Afterthought Sentry: {2}: This creature gains flying until end of turn. Whenever this creature attacks, exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AFTERTHOUGHT_SENTRY,
        "Afterthought Sentry",
        "{2}",
        &["Gargoyle"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("{2}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, exile up to one target card from a graveyard."),
    )
}
