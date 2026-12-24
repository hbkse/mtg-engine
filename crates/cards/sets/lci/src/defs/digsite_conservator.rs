use crate::ids::DIGSITE_CONSERVATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Digsite Conservator: Sacrifice this creature: Exile up to four target cards from a single graveyard. Activate only as a sorcery.
// When this creature dies, you may pay {4}. If you do, discover 4. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    let card = || TargetSpec::object(ObjectFilter::card_in_graveyard()).optional();
    CardDefinition::creature(
        DIGSITE_CONSERVATOR,
        "Digsite Conservator",
        "{2}",
        &["Gnome"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::SacrificeThis],
            vec![
                card(),
                card().same_zone_as(0),
                card().same_zone_as(0),
                card().same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
                Effect::exile(Objects::Target(2)),
                Effect::exile(Objects::Target(3)),
            ]),
        )
        .with_text("Sacrifice this creature: Exile up to four target cards from a single graveyard. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::when_dies(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{4}").unwrap(),
                life: 0,
            },
            then: Some(Box::new(Effect::discover(
                PlayerRef::Controller,
                Amount::Fixed(4),
            ))),
            otherwise: None,
        })
        .with_text("When this creature dies, you may pay {4}. If you do, discover 4."),
    )
}
