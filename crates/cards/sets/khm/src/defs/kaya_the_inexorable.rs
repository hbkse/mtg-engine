use crate::helpers::*;
use crate::ids::KAYA_THE_INEXORABLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kaya the Inexorable: +1: Put a ghostform counter on up to one target nontoken creature. It gains "When this creature dies or is put into exile, return it to its owner's hand and create a 1/1 white Spirit creature token with flying."
// −3: Exile target nonland permanent.
// −7: You get an emblem with "At the beginning of your upkeep, you may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost."
pub fn card() -> CardDefinition {
    let granted = Ability::triggered(
        Trigger::AnyOf(vec![
            Trigger::this_dies(),
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Exile)
                    .object(ObjectFilter::attached_self()),
            ),
        ]),
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::This),
            Effect::create_tokens(token("khm", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        ]),
    )
    .with_text("When this creature dies or is put into exile, return it to its owner's hand and create a 1/1 white Spirit creature token with flying.");
    let legendary_you_own = |zone| {
        ObjectFilter::in_zone(zone)
            .supertype(Supertype::Legendary)
            .not_type(CardType::Land)
            .owned_by(mtg_engine_core::target::ControllerFilter::You)
    };
    CardDefinition::planeswalker(
        KAYA_THE_INEXORABLE,
        "Kaya the Inexorable",
        "{3}{W}{B}",
        "Kaya",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(ObjectFilter::creature().token(false)).optional()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("ghostform"), 1),
                // Rule 611.2a: no duration.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::GainAbility(Box::new(granted)),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("+1: Put a ghostform counter on up to one target nontoken creature. It gains \"When this creature dies or is put into exile, return it to its owner's hand and create a 1/1 white Spirit creature token with flying.\""),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(nonland_permanent())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("−3: Exile target nonland permanent."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::your_upkeep(),
                    vec![],
                    Effect::CastIfAble {
less: 0,
                        what: Objects::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                legendary_you_own(FilterZone::Hand),
                                legendary_you_own(FilterZone::Graveyard),
                                legendary_you_own(FilterZone::Exile),
                            ]),
                        ),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                )
                .with_text("At the beginning of your upkeep, you may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost.")],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of your upkeep, you may cast a legendary spell from your hand, from your graveyard, or from among cards you own in exile without paying its mana cost.\""),
    )
}
