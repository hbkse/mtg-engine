use crate::helpers::*;
use crate::ids::SPELLWEAVER_VOLUTE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Spellweaver Volute: Enchant instant card in a graveyard
// Whenever you cast a sorcery spell, copy the enchanted instant card. You may cast the copy without paying its mana cost. If you do, exile the enchanted card and attach this Aura to another instant card in a graveyard.
pub fn card() -> CardDefinition {
    let instant_card = || ObjectFilter::card_in_graveyard().with_type(CardType::Instant);
    CardDefinition::aura(
        SPELLWEAVER_VOLUTE,
        "Spellweaver Volute",
        "{3}{U}{U}",
        instant_card(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Sorcery)),
            vec![],
            Effect::seq(vec![
                // Rules 707.12 / 608.2h: the copy is made in the graveyard;
                // if this Aura has left, of the card it last enchanted.
                Effect::cast_copy_of(Objects::Attached, true).named("cast"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("cast"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::exile(Objects::Attached),
                        // Rule 701.3: only while it's on the battlefield;
                        // with no such card it stays attached to nothing
                        // (704.5m).
                        Effect::when(
                            Condition::Matches {
                                what: Objects::Matching(ObjectFilter::attached_self()),
                                filter: ObjectFilter::permanent(),
                            },
                            Effect::seq(vec![
                                Effect::ChooseObjects {
                                    chooser: PlayerRef::Controller,
                                    filter: instant_card(),
                                    count: Amount::Fixed(1),
                                    add_to_chosen: false,
                                    per_type: false,
                                    up_to: false,
                                    together: vec![],
                                }
                                .named("next"),
                                Effect::Attach {
                                    what: Objects::This,
                                    to: Objects::named("next"),
                                },
                            ]),
                        ),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever you cast a sorcery spell, copy the enchanted instant card. You may cast the copy without paying its mana cost. If you do, exile the enchanted card and attach this Aura to another instant card in a graveyard."),
    )
}
