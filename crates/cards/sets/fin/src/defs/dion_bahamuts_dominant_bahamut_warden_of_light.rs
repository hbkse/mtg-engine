use crate::helpers::*;
use crate::ids::DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dion, Bahamut's Dominant: Dragonfire Dive — During your turn, Dion and other Knights you control have flying.
// When Dion enters, create a 2/2 white Knight creature token.
// {4}{W}{W}, {T}: Exile Dion, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // Bahamut, Warden of Light: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Wings of Light — Put a +1/+1 counter on each other creature you control. Those creatures gain flying until end of turn.
// III — Gigaflare — Destroy target permanent. Exile Bahamut, then return it to the battlefield (front face up).
// Flying
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other();
    CardDefinition::creature(
        DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT,
        "Dion, Bahamut's Dominant",
        "{3}{W}",
        &["Human", "Noble", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: creatures_you_control().any_of(vec![
                ObjectFilter::permanent().subtype("Knight"),
                ObjectFilter::attached_self(),
            ]),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fin", token_ids::KNIGHT_2_2_WHITE),
            1,
        ))
        .with_text("When Dion enters, create a 2/2 white Knight creature token."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{4}{W}{W}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("{4}{W}{W}, {T}: Exile Dion, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            DION_BAHAMUTS_DOMINANT_BAHAMUT_WARDEN_OF_LIGHT,
            "Bahamut, Warden of Light",
            "",
        )
        .also_type(CardType::Creature)
        .legendary()
        .with_subtypes(&["Saga", "Dragon"])
        .with_pt(5, 5)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Flying])
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![
                    put_counters(
                        Objects::Matching(others()),
                        CounterKind::PlusOnePlusOne,
                        1,
                    ),
                    Effect::gain_keyword(Objects::Matching(others()), Flying),
                ]),
            )
            .with_text("I, II — Wings of Light — Put a +1/+1 counter on each other creature you control. Those creatures gain flying until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::permanent()],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    // Rule 400.7: if Bahamut destroyed itself, there is
                    // nothing to exile and return.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Matching(ObjectFilter::attached_self()),
                            filter: ObjectFilter::permanent(),
                        },
                        Effect::seq(vec![
                            Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("III — Gigaflare — Destroy target permanent. Exile Bahamut, then return it to the battlefield (front face up)."),
        ),
    )
}
