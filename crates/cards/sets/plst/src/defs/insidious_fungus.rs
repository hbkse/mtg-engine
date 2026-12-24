use crate::helpers::*;
use crate::ids::INSIDIOUS_FUNGUS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Insidious Fungus: {2}, Sacrifice this creature: Choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Draw a card. Then you may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSIDIOUS_FUNGUS,
        "Insidious Fungus",
        "{G}",
        &["Fungus"],
        1,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                SpellMode::new(
                    vec![],
                    Effect::seq(vec![
                        Effect::draw(1),
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Controller),
                            filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                            min: 0,
                            max: 1,
                            destination: CardDestination::BattlefieldTapped,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ]),
                ),
            ],
            ..ActivatedAbility::new(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{2}, Sacrifice this creature: Choose one —"),
    )
}
