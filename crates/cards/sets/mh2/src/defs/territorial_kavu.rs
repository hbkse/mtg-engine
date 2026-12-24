use crate::helpers::{discard, domain};
use crate::ids::TERRITORIAL_KAVU;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Territorial Kavu: Domain — Territorial Kavu's power and toughness are each equal to the number of basic land types among lands you control.
// Whenever this creature attacks, choose one —
// • Discard a card. If you do, draw a card.
// • Exile up to one target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERRITORIAL_KAVU, "Territorial Kavu", "{R}{G}", &["Kavu"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: domain(),
            toughness: domain(),
        }))
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_attacks(),
                None,
                vec![
                    (
                        vec![],
                        Effect::seq(vec![
                            discard(1).named("discarded"),
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: Amount::named("discarded"),
                                    n: 1,
                                },
                                Effect::draw(1),
                            ),
                        ]),
                    ),
                    (
                        vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                        Effect::exile(Objects::Target(0)),
                    ),
                ],
                false,
            )
            .with_text("Whenever this creature attacks, choose one —\n• Discard a card. If you do, draw a card.\n• Exile up to one target card from a graveyard."),
        )
}
