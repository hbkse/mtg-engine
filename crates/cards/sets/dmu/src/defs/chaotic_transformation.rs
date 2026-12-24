use crate::helpers::one_exists;
use crate::ids::CHAOTIC_TRANSFORMATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, Predicate, SharedQuality, TargetSpec,
};

// Chaotic Transformation: Exile up to one target artifact, up to one target creature, up to one target enchantment, up to one target planeswalker, and/or up to one target land. For each permanent exiled this way, its controller reveals cards from the top of their library until they reveal a card that shares a card type with it, puts that card onto the battlefield, then shuffles.
pub fn card() -> CardDefinition {
    let types = [
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Planeswalker,
        CardType::Land,
    ];
    // Rule 115.3: five instances of the word "target", so one permanent may
    // be chosen for several of them.
    let targets = types
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let spec = TargetSpec::object(ObjectFilter::permanent().with_type(*t)).optional();
            if i == 0 { spec } else { spec.separate_word() }
        })
        .collect();
    // Ruling: a player who controlled several of them chooses which one
    // they're considering, each time anew.
    let left = || {
        ObjectFilter::in_zone(FilterZone::Any)
            .among(Objects::named("exiled"))
            .with(Predicate::LastControlledBy(ControllerFilter::ThatPlayer))
            .other_than(Objects::named("considered"))
    };
    let consider = Effect::choose_objects(PlayerRef::ThatPlayer, left(), 1)
        .named("it")
        .joining("considered");
    let reveal = Effect::RevealUntil {
        player: PlayerRef::ThatPlayer,
        // Rule 608.2h: the card types of the permanent as it last existed.
        filter: ObjectFilter::card_in_library().shares(
            SharedQuality::CardType,
            ObjectFilter::permanent().among(Objects::named("it")),
        ),
        destination: CardDestination::Battlefield,
        rest: RestDestination::ShuffleLibrary,
        count: None,
        choose: None,
    };
    CardDefinition::sorcery(CHAOTIC_TRANSFORMATION, "Chaotic Transformation", "{5}{R}").spell(
        targets,
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::RepeatWhile {
                    effect: Box::new(Effect::seq(vec![consider, reveal])),
                    condition: one_exists(left()),
                }),
            },
        ]),
    )
}
