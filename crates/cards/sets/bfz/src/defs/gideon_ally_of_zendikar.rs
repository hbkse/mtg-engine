use crate::helpers::*;
use crate::ids::GIDEON_ALLY_OF_ZENDIKAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, DamageShield, DamageTo, Effect, Objects, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Gideon, Ally of Zendikar: +1: Until end of turn, Gideon becomes a 5/5 Human Soldier Ally creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
// 0: Create a 2/2 white Knight Ally creature token.
// −4: You get an emblem with "Creatures you control get +1/+1."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GIDEON_ALLY_OF_ZENDIKAR,
        "Gideon, Ally of Zendikar",
        "{2}{W}{W}",
        "Gideon",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Human".into(), "Soldier".into(), "Ally".into()],
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![Ability::Keyword(Keyword::Indestructible)],
                        ..Default::default()
                    }),
                ),
                // Rule 615.1a: for the turn.
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("+1: Until end of turn, Gideon becomes a 5/5 Human Soldier Ally creature with indestructible that's still a planeswalker. Prevent all damage that would be dealt to him this turn."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("bfz", token_ids::KNIGHT_ALLY), 1),
        )
        .with_text("0: Create a 2/2 white Knight Ally creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::ModifyPowerToughness {
                    filter: creatures_you_control(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                })],
            },
        )
        .with_text("−4: You get an emblem with \"Creatures you control get +1/+1.\""),
    )
}
