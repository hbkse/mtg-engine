use crate::helpers::*;
use crate::ids::PATCHWORK_CRAWLER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Patchwork Crawler: {2}{U}: Exile target creature card from your graveyard and put a +1/+1 counter on this creature.
// This creature has all activated abilities of all creature cards exiled with it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATCHWORK_CRAWLER,
        "Patchwork Crawler",
        "{1}{U}",
        &["Zombie", "Horror"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Target(0)),
                plus_one_counter_on(Objects::This),
            ]),
        )
        .with_text("{2}{U}: Exile target creature card from your graveyard and put a +1/+1 counter on this creature."),
    )
    // Rules 613.1f, 607.2a.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::card_in_exile()
            .exiled_with_source()
            .with_type(CardType::Creature),
        false,
    )))
}
