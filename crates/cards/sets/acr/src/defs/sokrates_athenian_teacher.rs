use crate::helpers::*;
use crate::ids::SOKRATES_ATHENIAN_TEACHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sokrates, Athenian Teacher: Defender
// Sokrates has hexproof as long as it's untapped.
// Sokratic Dialogue — {T}: Until end of turn, target creature gains "If this creature would deal combat damage to a player, prevent that damage. This creature's controller and that player each draw half that many cards, rounded down."
pub fn card() -> CardDefinition {
    let draws_half = |player: PlayerRef| Effect::DrawCards {
        player,
        count: Amount::Half {
            of: Box::new(Amount::EventAmount),
            round_up: false,
        },
    };
    CardDefinition::creature(SOKRATES_ATHENIAN_TEACHER, "Sokrates, Athenian Teacher", "{1}{W}{U}", &["Human", "Advisor"], 0, 4)
        .legendary()
        .with_keywords(&[Keyword::Defender])
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(false),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::Prevent {
                        combat: Some(true),
                        to: None,
                        to_player: Some(Who::Any),
                        from: Some(ObjectFilter::attached_self()),
                        amount: PreventionAmount::All,
                        // Rule 615.12: "that many" is the damage it applied
                        // to, prevented or not.
                        then: Some(Box::new(Effect::seq(vec![
                            draws_half(PlayerRef::ControllerOf(That::Triggering)),
                            draws_half(PlayerRef::Triggering),
                        ]))),
                    }),
                ),
            )
            .with_text("Sokratic Dialogue — {T}: Until end of turn, target creature gains \"If this creature would deal combat damage to a player, prevent that damage. This creature's controller and that player each draw half that many cards, rounded down.\""),
        )
}
