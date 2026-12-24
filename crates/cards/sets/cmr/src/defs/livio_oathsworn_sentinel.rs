use crate::helpers::*;
use crate::ids::LIVIO_OATHSWORN_SENTINEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Livio, Oathsworn Sentinel: {1}{W}: Choose another target creature. Its controller may exile it with an aegis counter on it.
// {2}{W}, {T}: Return all exiled cards with aegis counters on them to the battlefield under their owners' control.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVIO_OATHSWORN_SENTINEL,
        "Livio, Oathsworn Sentinel",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            // Rule 608.2d: the creature's controller decides as it resolves.
            Effect::ChosenBy {
                chooser: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        put_counters(Objects::named("exiled"), named("aegis"), 1),
                    ])),
                }),
            },
        )
        .with_text("{1}{W}: Choose another target creature. Its controller may exile it with an aegis counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![],
            // Every such card, whatever exiled it (the ruling).
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile().with_counter(named("aegis")),
                ),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("{2}{W}, {T}: Return all exiled cards with aegis counters on them to the battlefield under their owners' control."),
    )
}
