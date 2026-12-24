use crate::helpers::gains_keyword_indefinitely;
use crate::ids::MIMIC_VAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mimic Vat: Imprint — Whenever a nontoken creature dies, you may exile that card. If you do, return each other card exiled with this artifact to its owner's graveyard. {3}, {T}: Create a token that's a copy of a card exiled with this artifact. It gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIMIC_VAT, "Mimic Vat", "{3}")
        .with_ability(
            // Rule 607.1c: linked to itself (it refers to the cards it
            // exiled), and 607.2a to the activated ability.
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().token(false)),
                vec![],
                Effect::Optional {
                    // Ruling: if the card left the graveyard, the ability does
                    // nothing (the exile can't happen, so the "if you do" part
                    // doesn't either).
                    effect: Box::new(Effect::when(
                        Condition::Matches {
                            what: Objects::Triggering,
                            filter: ObjectFilter::card_in_graveyard(),
                        },
                        Effect::seq(vec![
                            Effect::PutIntoGraveyard(Objects::ExiledWithThis),
                            Effect::ExileWithSource(Objects::Triggering),
                        ]),
                    )),
                },
            )
            .with_text("Imprint — Whenever a nontoken creature dies, you may exile that card. If you do, return each other card exiled with this artifact to its owner's graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mtg_engine_core::ability::Cost::Mana(mtg_engine_core::mana::ManaCost::parse("{3}").unwrap()),
                    mtg_engine_core::ability::Cost::Tap,
                ],
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::ExiledWithThis,
                        count: 1.into(),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
}.named("created"),
                    // "It gains haste" (611.2a): an effect, not part of the
                    // copiable values.
                    gains_keyword_indefinitely(
                        Objects::named("created"),
                        mtg_engine_core::ability::Keyword::Haste,
                    ),
                    Effect::Delayed {
                        at: mtg_engine_core::state::DelayedAt::NextEndStep,
                        effect: Box::new(Effect::exile(Objects::named("created"))), targets: vec![], this_turn: false,
                    },
                ]),
            )
            .with_text("{3}, {T}: Create a token that's a copy of a card exiled with this artifact. It gains haste. Exile it at the beginning of the next end step."),
        )
}
