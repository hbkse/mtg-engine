use crate::helpers::*;
use crate::ids::URABRASK_THE_GREAT_WORK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urabrask: First strike
// Whenever you cast an instant or sorcery spell, Urabrask deals 1 damage to target opponent. Add {R}.
// {R}: Exile Urabrask, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you've cast three or more instant and/or sorcery spells this turn.
// // The Great Work: (As this Saga enters and after your draw step, add a lore counter.)
// I — This Saga deals 3 damage to target opponent and each creature they control.
// II — Create three Treasure tokens.
// III — Until end of turn, you may cast instant and sorcery spells from any graveyard. If a spell cast this way would be put into a graveyard, exile it instead. Exile this Saga, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URABRASK_THE_GREAT_WORK,
        "Urabrask",
        "{2}{R}{R}",
        &["Phyrexian", "Praetor"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        // The mana is added as the ability resolves (not a mana ability).
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, Urabrask deals 1 damage to target opponent. Add {R}."),
    )
    .with_ability(
        // Rule 712.11a: it returns transformed.
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::spells_cast_this_turn(instant_or_sorcery_spell()),
                n: 3,
            }),
            ..ActivatedAbility::new(
                vec![mana("{R}")],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::put_onto_battlefield_transformed(
                        Objects::named("exiled"),
                        PlayerRef::OwnerOfThis,
                        None,
                    ),
                ]),
            )
        })
        .with_text("{R}: Exile Urabrask, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery and only if you've cast three or more instant and/or sorcery spells this turn."),
    )
    .with_back_face(
        CardDefinition::saga(URABRASK_THE_GREAT_WORK, "The Great Work", "")
            .with_color_indicator(&[Color::Red])
            .with_ability(
                Ability::chapter(
                    &[1],
                    vec![TargetSpec::opponent()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Several(vec![
                            DamageTo::Target(0),
                            DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                        ]),
                        amount: Amount::Fixed(3),
                    },
                )
                .with_text("I — This Saga deals 3 damage to target opponent and each creature they control."),
            )
            .with_ability(
                Ability::chapter(
                    &[2],
                    vec![],
                    Effect::create_tokens(token("mom", token_ids::TREASURE), 3),
                )
                .with_text("II — Create three Treasure tokens."),
            )
            .with_ability(
                // Rules 113.1b / 601.3 / 614.1a: a permission the player has
                // until end of turn, with its exile rider; 712.11: the Saga
                // returns front face up.
                Ability::chapter(
                    &[3],
                    vec![],
                    Effect::seq(vec![
                        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::MayPlay {
                                filter: ObjectFilter::card_in_graveyard()
                                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                                cast_only: true,
                                free: false,
                                once_per_type: false,
                                condition: None,
                                additional_costs: vec![],
                                life_for_mana_value: false,
                                exiled_instead_of_graveyard: true,
                            })]),
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ]),
                )
                .with_text("III — Until end of turn, you may cast instant and sorcery spells from any graveyard. If a spell cast this way would be put into a graveyard, exile it instead. Exile this Saga, then return it to the battlefield (front face up)."),
            ),
    )
}
