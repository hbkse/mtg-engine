use crate::helpers::*;
use crate::ids::GIDEON_OF_THE_TRIALS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CharacteristicChanges, DamageShield, DamageTo, Effect, Objects, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon of the Trials: +1: Until your next turn, prevent all damage target permanent would deal.
// 0: Until end of turn, Gideon becomes a 4/4 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
// 0: You get an emblem with "As long as you control a Gideon planeswalker, you can't lose the game and your opponents can't win the game."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GIDEON_OF_THE_TRIALS,
        "Gideon of the Trials",
        "{1}{W}{W}",
        "Gideon",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(ObjectFilter::permanent())],
            // Rules 615.1a, 611.2a.
            Effect::UntilYourNextTurn(Box::new(
                DamageShield::dealt_by(Objects::Target(0)).effect(),
            )),
        )
        .with_text("+1: Until your next turn, prevent all damage target permanent would deal."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Human", "Soldier"]),
                        set_base_pt: Some((4, 4)),
                        add_abilities: vec![Ability::Keyword(Keyword::Indestructible)],
                        ..Default::default()
                    }),
                ),
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("0: Until end of turn, Gideon becomes a 4/4 Human Soldier creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::as_long_as(
                    control_at_least(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .subtype("Gideon"),
                        1,
                    ),
                    StaticAbility::cant_lose_nor_opponents_win(),
                )],
            },
        )
        .with_text("0: You get an emblem with \"As long as you control a Gideon planeswalker, you can't lose the game and your opponents can't win the game.\""),
    )
}
