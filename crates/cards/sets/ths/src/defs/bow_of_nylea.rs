use crate::helpers::*;
use crate::ids::BOW_OF_NYLEA;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bow of Nylea: Attacking creatures you control have deathtouch.
// {1}{G}, {T}: Choose one —
// • Put a +1/+1 counter on target creature.
// • Bow of Nylea deals 2 damage to target creature with flying.
// • You gain 3 life.
// • Put up to four target cards from your graveyard on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BOW_OF_NYLEA, "Bow of Nylea", "{1}{G}{G}")
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(Ability::grant(
            creatures_you_control().attacking(),
            Keyword::Deathtouch,
        ))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(
                        vec![TargetSpec::creature()],
                        plus_one_counter(Objects::Target(0)),
                    ),
                    SpellMode::new(
                        vec![TargetSpec::object(
                            ObjectFilter::creature().with_keyword(Keyword::Flying),
                        )],
                        Effect::damage(2, 0),
                    ),
                    SpellMode::new(vec![], Effect::gain_life(3)),
                    SpellMode::new(
                        vec![
                            TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())
                                .up_to(Amount::Fixed(4)),
                        ],
                        Effect::PutIntoLibrary {
                            what: Objects::EachTarget,
                            position: LibraryPosition::BottomInAnyOrder,
                        },
                    ),
                ],
                ..ActivatedAbility::new(
                    vec![mana("{1}{G}"), Cost::Tap],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("{1}{G}, {T}: Choose one —"),
        )
}
