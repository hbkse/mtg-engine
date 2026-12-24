use crate::ids::BIGGER_ON_THE_INSIDE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Bigger on the Inside: Enchant artifact or land
// Enchanted permanent has "{T}: Target player adds two mana of any one color. The next spell they cast this turn has cascade." (When they cast their next spell, they exile cards from the top of their library until they exile a nonland card that costs less. They may cast it without paying its mana cost. They put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    // Rule 611.2f: the spell after the ones they've cast as this resolves,
    // from when they begin to cast it.
    let next = || {
        Box::new(Amount::Plus(
            Box::new(Amount::count_this_turn(
                EventFilter::cast(Who::Any, ObjectFilter::spell())
                    .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
            )),
            1,
        ))
    };
    CardDefinition::aura(
        BIGGER_ON_THE_INSIDE,
        "Bigger on the Inside",
        "{3}{R}{G}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // Rule 605.1a: it has a target, so it isn't a mana ability.
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::Target(0),
                        effect: Box::new(Effect::produce(ManaProduce::Choice {
                            options: ManaType::ALL[..5].to_vec(),
                            count: 2,
                        })),
                    },
                    Effect::player_gets(
                        PlayerRef::Target(0),
                        StaticAbility::SpellsYouCastHave {
                            spells: ObjectFilter::spell().with(
                                Predicate::NthSpellThisTurnAmount {
                                    min: next(),
                                    max: Some(next()),
                                    among: None,
                                },
                            ),
                            ability: Box::new(Ability::cascade()),
                        },
                    ),
                ]),
            )
            .with_text("{T}: Target player adds two mana of any one color. The next spell they cast this turn has cascade."),
        ),
    }))
}
