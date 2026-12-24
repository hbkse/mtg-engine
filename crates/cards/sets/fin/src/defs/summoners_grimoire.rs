use crate::helpers::*;
use crate::ids::SUMMONERS_GRIMOIRE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Summoner's Grimoire: Job select
// Equipped creature is a Shaman in addition to its other types and has "Whenever this creature attacks, you may put a creature card from your hand onto the battlefield. If that card is an enchantment card, it enters tapped and attacking."
// Abraxas — Equip {3}
pub fn card() -> CardDefinition {
    let put = |tapped| Effect::PutOntoBattlefield {
        what: Objects::named("chosen"),
        owner_controls: false,
        tapped,
        counters: vec![],
        under: None,
        attached_to: None,
    };
    CardDefinition::equipment(SUMMONERS_GRIMOIRE, "Summoner's Grimoire", "{3}{G}", "{3}")
        .with_subtypes(&["Book", "Equipment"])
        .with_ability(Ability::job_select())
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Shaman"]),
            ..Default::default()
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_hand()
                                .you_own()
                                .with_type(CardType::Creature),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }.named("chosen"),
                        // Rule 508.4: an enchantment card enters tapped and
                        // attacking (it was never declared as an attacker).
                        Effect::if_else(
                            Condition::Matches {
                                what: Objects::named("chosen"),
                                filter: ObjectFilter::card_in_hand()
                                    .with_type(CardType::Enchantment),
                            },
                            Effect::seq(vec![
                                put(true).named("entered"),
                                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                            ]),
                            put(false),
                        ),
                    ]),
                )
                .with_text("Whenever this creature attacks, you may put a creature card from your hand onto the battlefield. If that card is an enchantment card, it enters tapped and attacking."),
            ),
        }))
}
