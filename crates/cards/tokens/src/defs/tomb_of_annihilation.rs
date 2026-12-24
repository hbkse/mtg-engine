use crate::helpers::lose;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Tomb of Annihilation (rules 309.4, 309.4c): each room's ability, and the
// rooms its arrows lead to.
pub fn token() -> CardDefinition {
    // "Each player loses 2 life unless they [cost]" (rule 118.12).
    let unless = |cost: ResolutionCost| Effect::ForEachPlayer {
        players: PlayerRef::EachPlayer,
        effect: Box::new(Effect::PayOrElse {
            payer: PlayerRef::ThatPlayer,
            cost,
            then: None,
            otherwise: Some(Box::new(lose(2, PlayerRef::ThatPlayer))),
        }),
    };
    // One of each, chosen in turn, then sacrificed together (rule 701.21a).
    let choose = |filter: ObjectFilter| Effect::ChooseObjects {
        chooser: PlayerRef::Controller,
        filter: filter.you_control(),
        count: Amount::Fixed(1),
        add_to_chosen: false,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    let creature = ObjectFilter::creature();
    let another = |t| {
        ObjectFilter::permanent()
            .with_type(t)
            .other_than(Objects::named("chosen"))
    };
    CardDefinition::dungeon("Tomb of Annihilation")
        .dungeon_room(
            "Trapped Entry",
            vec![],
            lose(1, PlayerRef::EachPlayer),
            &[1, 3],
            "Trapped Entry — Each player loses 1 life.",
        )
        .dungeon_room(
            "Veils of Fear",
            vec![],
            unless(ResolutionCost::Discard { count: 1 }),
            &[2],
            "Veils of Fear — Each player loses 2 life unless they discard a card.",
        )
        .dungeon_room(
            "Sandfall Cell",
            vec![],
            unless(ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().any_type(&[
                    CardType::Creature,
                    CardType::Artifact,
                    CardType::Land,
                ]),
            }),
            &[4],
            "Sandfall Cell — Each player loses 2 life unless they sacrifice a creature, artifact, or land of their choice.",
        )
        .dungeon_room(
            "Oubliette",
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(1)),
                },
                choose(creature).named("chosen"),
                choose(another(CardType::Artifact)).joining("chosen"),
                choose(another(CardType::Land)).joining("chosen"),
                Effect::sacrifice(Objects::named("chosen")),
            ]),
            &[4],
            "Oubliette — Discard a card and sacrifice a creature, an artifact, and a land.",
        )
        .dungeon_room(
            "Cradle of the Death God",
            vec![],
            Effect::create_tokens(crate::helpers::token("afr", token_ids::THE_ATROPAL), 1),
            &[],
            "Cradle of the Death God — Create The Atropal, a legendary 4/4 black God Horror creature token with deathtouch.",
        )
}
