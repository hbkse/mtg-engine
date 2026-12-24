use crate::helpers::*;
use crate::ids::WEREWOLF_PACK_LEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Werewolf Pack Leader: Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, draw a card.
// {3}{G}: Until end of turn, this creature has base power and toughness 5/3, gains trample, and is a Werewolf.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEREWOLF_PACK_LEADER,
        "Werewolf Pack Leader",
        "{G}{G}",
        &["Human", "Werewolf"],
        3,
        3,
    )
    // Rules 207.2c / 603.4.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::draw(1),
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, draw a card."),
    )
    // Rules 613.1d / 613.1f / 613.4b.
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    // "Is a Werewolf": in addition to its other types (rule 205.1b).
                    add_subtypes: vec!["Werewolf".into()],
                    add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                    set_base_pt: Some((5, 3)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{3}{G}: Until end of turn, this creature has base power and toughness 5/3, gains trample, and is a Werewolf."),
    )
}
