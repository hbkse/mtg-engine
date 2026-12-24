use crate::ids::THE_SOUL_STONE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{ManaCost, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Soul Stone: Indestructible
// {T}: Add {B}.
// {6}{B}, {T}, Exile a creature you control: Harness The Soul Stone. (Once harnessed, its ∞ ability is active.)
// ∞ — At the beginning of your upkeep, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_SOUL_STONE, "The Soul Stone", "{1}{B}")
        .legendary()
        .with_subtypes(&["Infinity", "Stone"])
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(ManaCost::parse("{6}{B}").expect("a mana cost")),
                    Cost::Tap,
                    Cost::ExileMatching(ObjectFilter::creature().you_control()),
                ],
                vec![],
                Effect::Harness(Objects::This),
            )
            .with_text("{6}{B}, {T}, Exile a creature you control: Harness The Soul Stone."),
        )
        .with_ability(Ability::infinity(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_control(),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("At the beginning of your upkeep, return target creature card from your graveyard to the battlefield."),
        ))
}
