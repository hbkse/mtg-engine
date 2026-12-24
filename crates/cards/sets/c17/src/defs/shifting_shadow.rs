use crate::helpers::*;
use crate::ids::SHIFTING_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Shifting Shadow: Enchant creature
// Enchanted creature has haste and "At the beginning of your upkeep, destroy this creature. Reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and attach Shifting Shadow to it, then put all other cards revealed this way on the bottom of your library in a random order."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHIFTING_SHADOW,
        "Shifting Shadow",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Matching(ObjectFilter::attached_self())),
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: None,
                        choose: None,
                    }
                    .named("revealed"),
                    // Rule 201.5a: the Aura that granted this ability, if
                    // it's still on the battlefield.
                    Effect::Attach {
                        what: Objects::Matching(ObjectFilter::permanent().granting_source()),
                        to: Objects::named("revealed"),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, destroy this creature. Reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and attach Shifting Shadow to it, then put all other cards revealed this way on the bottom of your library in a random order."),
        ),
    }))
}
