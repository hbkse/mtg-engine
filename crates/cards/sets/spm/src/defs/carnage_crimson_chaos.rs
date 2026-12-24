use crate::helpers::*;
use crate::ids::CARNAGE_CRIMSON_CHAOS;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Carnage, Crimson Chaos: Trample
// When Carnage enters, return target creature card with mana value 3 or less from your graveyard to the battlefield. It gains "This creature attacks each combat if able" and "When this creature deals combat damage to a player, sacrifice it."
// Mayhem {B}{R}
pub fn card() -> CardDefinition {
    let gains = |ability: Ability| Effect::Continuous {
        what: Objects::named("entered"),
        kind: ContinuousEffectKind::GainAbility(Box::new(ability)),
        until_end_of_turn: false,
    };
    CardDefinition::creature(
        CARNAGE_CRIMSON_CHAOS,
        "Carnage, Crimson Chaos",
        "{2}{B}{R}",
        &["Symbiote", "Villain"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(3))],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }.named("entered"),
                gains(Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::attached_self(),
                    restriction: Restriction::AttacksEachCombatIfAble,
                })),
                gains(
                    Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        Effect::sacrifice(Objects::This),
                    )
                    .with_text("When this creature deals combat damage to a player, sacrifice it."),
                ),
            ]),
        )
        .with_text("When Carnage enters, return target creature card with mana value 3 or less from your graveyard to the battlefield. It gains \"This creature attacks each combat if able\" and \"When this creature deals combat damage to a player, sacrifice it.\""),
    )
    .with_ability(Ability::mayhem("{B}{R}"))
}
