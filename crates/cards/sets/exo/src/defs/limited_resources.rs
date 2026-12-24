use crate::helpers::*;
use crate::ids::LIMITED_RESOURCES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Limited Resources: When this enchantment enters, each player chooses five lands they control and sacrifices the rest.
// Players can't play lands as long as ten or more lands are on the battlefield.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::enchantment(LIMITED_RESOURCES, "Limited Resources", "{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: lands().controlled_by_that_player(),
                            count: Amount::Fixed(5),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }
                    .named("chosen"),
                    Effect::sacrifice_by(
                        Objects::Matching(lands().other_than(Objects::named("chosen"))),
                        PlayerRef::EachPlayer,
                    ),
                ]),
            )
            .with_text("When this enchantment enters, each player chooses five lands they control and sacrifices the rest."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(lands()),
                n: 10,
            },
            StaticAbility::cant_play_lands(Who::Any),
        ))
}
