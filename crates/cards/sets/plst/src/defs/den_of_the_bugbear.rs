use crate::helpers::*;
use crate::ids::DEN_OF_THE_BUGBEAR;
use crate::token_ids;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Den of the Bugbear: If you control two or more other lands, this land enters tapped.
// {T}: Add {R}.
// {3}{R}: Until end of turn, this land becomes a 3/2 red Goblin creature with "Whenever this creature attacks, create a 1/1 red Goblin creature token that's tapped and attacking." It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(DEN_OF_THE_BUGBEAR, "Den of the Bugbear")
        // Rule 614.1c: enters tapped while you control two or more other lands.
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control()
                        .other(),
                ),
                n: 2,
            },
            StaticAbility::EntersTapped {
                filter: ObjectFilter::attached_self(),
            },
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Goblin".into()],
                        set_colors: Some(vec![Color::Red]),
                        add_abilities: vec![Ability::triggered(
                            Trigger::this_attacks(),
                            vec![],
                            Effect::seq(vec![
                                Effect::create_tokens_for(
                                    PlayerRef::Controller,
                                    token("afr", token_ids::GOBLIN_1_1_RED),
                                    Amount::Fixed(1),
                                )
                                .tokens_tapped().named("created"),
                                Effect::PutIntoCombatAttacking(Objects::named("created")),
                            ]),
                        )
                        .with_text("Whenever this creature attacks, create a 1/1 red Goblin creature token that's tapped and attacking.")],
                        set_base_pt: Some((3, 2)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{3}{R}: Until end of turn, this land becomes a 3/2 red Goblin creature with \"Whenever this creature attacks, create a 1/1 red Goblin creature token that's tapped and attacking.\" It's still a land."),
        )
}
