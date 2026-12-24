use crate::helpers::*;
use crate::ids::EDGAR_MASTER_MACHINIST;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Edgar, Master Machinist: Once during each of your turns, you may cast an artifact spell from your graveyard. If you cast a spell this way, that artifact enters tapped.
// Tools — Whenever Edgar attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(EDGAR_MASTER_MACHINIST, "Edgar, Master Machinist", "{2}{R}{W}", &["Human", "Artificer", "Noble"], 2, 4)
        .legendary()
        // Rule 601.3: once during each of your turns.
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::PermissionUnusedThisTurn,
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        // Rule 614.1c: "that artifact enters tapped".
        .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
            Box::new(Ability::Static(StaticAbility::EntersTapped {
                filter: ObjectFilter::attached_self(),
            })),
        )))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Aggregate {
                        over: Objects::Matching(artifact().you_control()),
                        what: Aggregate::GreatestManaValue,
                    },
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Tools — Whenever Edgar attacks, it gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control."),
        )
}
