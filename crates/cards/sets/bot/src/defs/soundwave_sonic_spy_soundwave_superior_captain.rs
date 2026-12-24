use crate::helpers::*;
use crate::ids::SOUNDWAVE_SONIC_SPY_SOUNDWAVE_SUPERIOR_CAPTAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};

// Soundwave, Sonic Spy: More Than Meets the Eye {2}{W}{U}{B} (You may cast this card converted for {2}{W}{U}{B}.)
// Whenever one or more creature tokens you control deal combat damage to a player, exile target instant or sorcery card with mana value equal to the damage dealt from their graveyard. Copy it. You may cast the copy without paying its mana cost. If you do, convert Soundwave.
// Soundwave, Superior Captain: Whenever you cast a spell with an odd mana value, convert Soundwave. If you do, create Ravage, a legendary 3/3 black Robot artifact creature token with menace and deathtouch.
// Whenever you cast a spell with an even mana value, convert Soundwave. If you do, create Laserbeak, a legendary 2/2 blue Robot artifact creature token with flying and hexproof.
pub fn card() -> CardDefinition {
    let heard = || {
        EventFilter::player_dealt_damage(Who::Any, Some(true))
            .source(creatures_you_control().token(true))
    };
    let cast = |parity, robot, text: &str| {
        Ability::triggered(
            // Rule 202.3e: the X chosen counts.
            Trigger::you_cast(ObjectFilter::spell().with(Predicate::ManaValueParity(parity))),
            vec![],
            Effect::seq(vec![
                Effect::Convert(Objects::This).named("converted"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("converted"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                    Effect::create_tokens(token("bot", robot), 1),
                ),
            ]),
        )
        .with_text(text)
    };
    CardDefinition::creature(
        SOUNDWAVE_SONIC_SPY_SOUNDWAVE_SUPERIOR_CAPTAIN,
        "Soundwave, Sonic Spy",
        "{1}{W}{U}{B}",
        &["Robot"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{2}{W}{U}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(heard()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .owned_by(ControllerFilter::TriggeringPlayer)
                    // Rule 603.2c: the damage those tokens dealt together, in the
                    // combat damage step that triggered this.
                    .mana_value_amount(Amount::SumEvents {
                        event: heard(),
                        window: Window::ThisStep,
                    }),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::cast_copy_of(Objects::named("exiled"), true).named("cast"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("cast"),
                        n: 1,
                    },
                    Effect::Convert(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever one or more creature tokens you control deal combat damage to a player, exile target instant or sorcery card with mana value equal to the damage dealt from their graveyard. Copy it. You may cast the copy without paying its mana cost. If you do, convert Soundwave."),
    )
    .with_back_face(
        CardDefinition::artifact(
            SOUNDWAVE_SONIC_SPY_SOUNDWAVE_SUPERIOR_CAPTAIN,
            "Soundwave, Superior Captain",
            "",
        )
        .legendary()
        .with_color_indicator(&[Color::White, Color::Blue, Color::Black])
        .with_ability(cast(1, token_ids::RAVAGE, "Whenever you cast a spell with an odd mana value, convert Soundwave. If you do, create Ravage, a legendary 3/3 black Robot artifact creature token with menace and deathtouch."))
        .with_ability(cast(0, token_ids::LASERBEAK, "Whenever you cast a spell with an even mana value, convert Soundwave. If you do, create Laserbeak, a legendary 2/2 blue Robot artifact creature token with flying and hexproof.")),
    )
}
