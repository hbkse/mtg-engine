use crate::ids::IDRIS_SOUL_OF_THE_TARDIS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Idris, Soul of the TARDIS: Vanishing 3
// Imprint — When Idris enters, exile another artifact you control until Idris leaves the battlefield.
// Idris has all activated and triggered abilities of the exiled card and gets +X/+X, where X is the exiled card's mana value.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    let mana_value = || Amount::Aggregate {
        over: Objects::Matching(exiled()),
        what: Aggregate::TotalManaValue,
    };
    CardDefinition::creature(
        IDRIS_SOUL_OF_THE_TARDIS,
        "Idris, Soul of the TARDIS",
        "{1}{U}{R}",
        &["Human", "Incarnation"],
        3,
        3,
    )
    .legendary()
    .vanishing(Some(3))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
                1,
            )
            .named("chosen"),
            Effect::Exile {
                what: Objects::named("chosen"),
                until_source_leaves: true,
            },
        ]))
        .with_text("Imprint — When Idris enters, exile another artifact you control until Idris leaves the battlefield."),
    )
    // Rules 607.2a / 613.1f: the card its imprint ability exiled.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        exiled(),
        true,
    )))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: mana_value(),
        toughness: mana_value(),
    }))
}
