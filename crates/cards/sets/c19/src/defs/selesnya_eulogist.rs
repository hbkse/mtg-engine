use crate::helpers::mana;
use crate::ids::SELESNYA_EULOGIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selesnya Eulogist: {2}{G}: Exile target creature card from a graveyard, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELESNYA_EULOGIST,
        "Selesnya Eulogist",
        "{2}{G}",
        &["Centaur", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::populate()]),
        )
        .with_text("{2}{G}: Exile target creature card from a graveyard, then populate."),
    )
}
