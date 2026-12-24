use crate::helpers::*;
use crate::ids::INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Invasion of Kylem: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, up to two target creatures each get +2/+0 and gain vigilance and haste until end of turn.
// // Valor's Reach Tag Team: Create two 3/2 red and white Warrior creature tokens with "Whenever this creature and at least one other creature token attack, put a +1/+1 counter on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM,
        "Invasion of Kylem",
        "{2}{R}{W}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                        Keyword::Vigilance,
                    ))),
                ),
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Haste))),
                ),
            ]),
        )
        .with_text("When this Siege enters, up to two target creatures each get +2/+0 and gain vigilance and haste until end of turn."),
    )
    .with_back_face(
        CardDefinition::sorcery(
            INVASION_OF_KYLEM_VALORS_REACH_TAG_TEAM,
            "Valor's Reach Tag Team",
            "",
        )
        .with_color_indicator(&[Color::Red, Color::White])
        .spell(
            vec![],
            Effect::create_tokens(token("mom", token_ids::WARRIOR_3_2_WHITE_RED), 2),
        ),
    )
}
