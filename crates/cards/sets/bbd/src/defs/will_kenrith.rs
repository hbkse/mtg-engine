use crate::helpers::you_cast_instant_or_sorcery;
use crate::ids::WILL_KENRITH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Will Kenrith: +2: Until your next turn, up to two target creatures each have base power and toughness 0/3 and lose all abilities.
// −2: Target player draws two cards. Until your next turn, instant, sorcery, and planeswalker spells that player casts cost {2} less to cast.
// −8: Target player gets an emblem with "Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy."
// Partner with Rowan Kenrith
// Will Kenrith can be your commander.
pub fn card() -> CardDefinition {
    // "Will Kenrith can be your commander" chooses a Commander deck's
    // commander (rule 903.3a): it does nothing in this game.
    CardDefinition::planeswalker(WILL_KENRITH, "Will Kenrith", "{4}{U}{U}", "Will", 4).legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![
                TargetSpec::creature().optional(),
                TargetSpec::creature().optional(),
            ],
            // Rule 611.2a: until your next turn.
            Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                Effect::set_base_power_toughness(
                    Objects::EachTarget,
                    Amount::Fixed(0),
                    Amount::Fixed(3),
                    true,
                ),
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                ),
            ]))),
        )
        .with_text("+2: Until your next turn, up to two target creatures each have base power and toughness 0/3 and lose all abilities."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::CostReduction {
                        spells: ObjectFilter::spell().any_type(&[
                            CardType::Instant,
                            CardType::Sorcery,
                            CardType::Planeswalker,
                        ]),
                        amount: 2,
                        per: None,
                    },
                ))),
            ]),
        )
        .with_text("−2: Target player draws two cards. Until your next turn, instant, sorcery, and planeswalker spells that player casts cost {2} less to cast."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::player()],
            Effect::CreateEmblem {
                player: PlayerRef::Target(0),
                abilities: vec![Ability::triggered(
                    you_cast_instant_or_sorcery(),
                    vec![],
                    Effect::copy_spell(Objects::Triggering),
                )
                .with_text("Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.")],
            },
        )
        .with_text("−8: Target player gets an emblem with \"Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.\""),
    )
    // Rule 702.124j.
    .partner_with("Rowan Kenrith")
}
