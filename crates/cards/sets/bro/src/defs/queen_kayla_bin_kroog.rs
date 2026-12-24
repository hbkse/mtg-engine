use crate::helpers::*;
use crate::ids::QUEEN_KAYLA_BIN_KROOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Queen Kayla bin-Kroog: {4}, {T}: Discard all the cards in your hand, then draw that many cards. You may choose an artifact or creature card with mana value 1 you discarded this way, then do the same for artifact or creature cards with mana values 2 and 3. Return those cards to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // "An artifact or creature card with mana value `mv` you discarded
    // this way" (rule 608.2c: the cards the discard moved; 400.7j: found
    // wherever they went, exile if a replacement sent them there).
    let choose = |mv: u32| Effect::ChooseObjects {
        chooser: PlayerRef::Controller,
        filter: ObjectFilter::in_zone(FilterZone::Any)
            .you_own()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .mana_value(mv)
            .among(Objects::named("discarded")),
        count: Amount::Fixed(1),
        add_to_chosen: false,
        per_type: false,
        up_to: true,
        together: vec![],
    };
    CardDefinition::creature(
        QUEEN_KAYLA_BIN_KROOG,
        "Queen Kayla bin-Kroog",
        "{1}{R}{W}",
        &["Human", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                }.named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
                choose(1).named("chosen"),
                choose(2).joining("chosen"),
                choose(3).joining("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("{4}, {T}: Discard all the cards in your hand, then draw that many cards. You may choose an artifact or creature card with mana value 1 you discarded this way, then do the same for artifact or creature cards with mana values 2 and 3. Return those cards to the battlefield. Activate only as a sorcery."),
    )
}
