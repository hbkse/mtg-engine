use crate::ids::SINGE_MIND_OGRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Singe-Mind Ogre: When this creature enters, target player reveals a card at random from their hand, then loses life equal to that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SINGE_MIND_OGRE, "Singe-Mind Ogre", "{2}{B}{R}", &["Ogre", "Mutant"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(
                        ObjectFilter::card_in_hand().controlled_by(ControllerFilter::TargetPlayer(0)),
                    ),
                    filter: ObjectFilter::card_in_hand(),
                    count: 1,
                }.named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("revealed"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, target player reveals a card at random from their hand, then loses life equal to that card's mana value."),
    )
}
