use crate::helpers::*;
use crate::ids::MASSIMO_THE_MAGICIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Massimo, the Magician: Whenever Massimo or another creature you control enters, exile up to one target instant or sorcery card with mana value 1 from your graveyard. If a card is exiled this way, that creature gains "Whenever this creature deals combat damage to a player, copy the exiled card. You may cast the copy without paying its mana cost."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASSIMO_THE_MAGICIAN,
        "Massimo, the Magician",
        "{U}{R}{W}",
        &["Cat", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // "Massimo or another creature you control".
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().other(),
            ])),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .mana_value(1)
                    .you_own(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::card_in_exile(),
                    },
                    // Rule 611.2a: no duration.
                    Effect::Continuous {
                        what: Objects::Triggering,
                        kind: ContinuousEffectKind::GainAbility(Box::new(
                            Ability::triggered(
                                Trigger::this_deals_combat_damage_to_player(),
                                vec![],
                                Effect::cast_copy_of(Objects::named("exiled"), true),
                            )
                            .with_text("Whenever this creature deals combat damage to a player, copy the exiled card. You may cast the copy without paying its mana cost."),
                        )),
                        until_end_of_turn: false,
                    },
                ),
            ]),
        )
        .with_text("Whenever Massimo or another creature you control enters, exile up to one target instant or sorcery card with mana value 1 from your graveyard. If a card is exiled this way, that creature gains \"Whenever this creature deals combat damage to a player, copy the exiled card. You may cast the copy without paying its mana cost.\""),
    )
}
