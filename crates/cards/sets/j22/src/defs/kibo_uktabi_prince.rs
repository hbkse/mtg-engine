use crate::helpers::*;
use crate::ids::KIBO_UKTABI_PRINCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Kibo, Uktabi Prince: {T}: Each player creates a colorless artifact token named Banana with "{T}, Sacrifice this token: Add {R} or {G}. You gain 2 life."
// Whenever an artifact an opponent controls is put into a graveyard from the battlefield, put a +1/+1 counter on each creature you control that's an Ape or a Monkey.
// Whenever Kibo attacks, defending player sacrifices an artifact of their choice.
pub fn card() -> CardDefinition {
    // Rule 605.1a: a mana ability, though it gains life too.
    let banana = CardDefinition::artifact_token("Banana", &[]).with_ability(
        Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: vec![ManaType::Red, ManaType::Green],
                    count: 1,
                }),
                Effect::gain_life(2),
            ]),
        )
        .with_text("{T}, Sacrifice this token: Add {R} or {G}. You gain 2 life."),
    );
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        KIBO_UKTABI_PRINCE,
        "Kibo, Uktabi Prince",
        "{2}{G}",
        &["Monkey", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::CreateTokens {
                    player: PlayerRef::ThatPlayer,
                    token: Box::new(banana),
                    count: 1.into(),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                }),
            },
        )
        .with_text("{T}: Each player creates a colorless artifact token named Banana with \"{T}, Sacrifice this token: Add {R} or {G}. You gain 2 life.\""),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                artifact().opponent_controls(),
                FilterZone::Battlefield,
            ),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control().any_of(vec![
                    ObjectFilter::creature().subtype("Ape"),
                    ObjectFilter::creature().subtype("Monkey"),
                ])),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Whenever an artifact an opponent controls is put into a graveyard from the battlefield, put a +1/+1 counter on each creature you control that's an Ape or a Monkey."),
    )
    .with_ability(
        Ability::when_attacks(Effect::PlayerSacrifices {
            player: PlayerRef::DefendingPlayer,
            filter: artifact(),
            count: Amount::Fixed(1),
        })
        .with_text("Whenever Kibo attacks, defending player sacrifices an artifact of their choice."),
    )
}
