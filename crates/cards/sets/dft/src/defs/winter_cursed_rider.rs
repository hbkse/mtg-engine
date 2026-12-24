use crate::helpers::*;
use crate::ids::WINTER_CURSED_RIDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Winter, Cursed Rider: Ward—Pay 2 life.
// Artifacts you control have "Ward—Pay 2 life."
// Exhaust — {2}{U}{B}, {T}, Exile X artifact cards from your graveyard: Each other nonartifact creature gets -X/-X until end of turn. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::ExiledForCost,
        what: Aggregate::Count,
    };
    CardDefinition::creature(
        WINTER_CURSED_RIDER,
        "Winter, Cursed Rider",
        "{U}{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::ward("", 2))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
        ability: Box::new(Ability::ward("", 2)),
    }))
    .with_ability(
        Ability::exhaust(
            vec![
                Cost::Mana(cost("{2}{U}{B}")),
                Cost::Tap,
                Cost::ExileAnyNumber {
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Artifact),
                    together: vec![],
                },
            ],
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::creature()
                        .not_type(CardType::Artifact)
                        .other(),
                ),
                power: Amount::Scaled(Box::new(x()), -1),
                toughness: Amount::Scaled(Box::new(x()), -1),
            },
            false,
        )
        .with_text("Exhaust — {2}{U}{B}, {T}, Exile X artifact cards from your graveyard: Each other nonartifact creature gets -X/-X until end of turn."),
    )
}
