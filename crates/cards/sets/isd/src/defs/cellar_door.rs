use crate::helpers::*;
use crate::ids::CELLAR_DOOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cellar Door: {3}, {T}: Target player puts the bottom card of their library into their graveyard. If it's a creature card, you create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CELLAR_DOOR, "Cellar Door", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::PutIntoGraveyard(Objects::BottomOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                }).named("put away"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("put away"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    },
                    Effect::create_tokens(token("isd", token_ids::ZOMBIE_2_2_BLACK), 1),
                ),
            ]),
        )
        .with_text("{3}, {T}: Target player puts the bottom card of their library into their graveyard. If it's a creature card, you create a 2/2 black Zombie creature token."),
    )
}
