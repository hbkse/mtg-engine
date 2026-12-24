use crate::helpers::*;
use crate::ids::ALONG_THE_CROOKED_WAY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Along the Crooked Way: When this enchantment enters, return target creature card from your graveyard to your hand.
// Whenever a creature card leaves your graveyard, amass Goblins 1.
// {1}{B}: Goblins and Orcs you control gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALONG_THE_CROOKED_WAY, "Along the Crooked Way", "{2}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, return target creature card from your graveyard to your hand."),
        )
        // Rule 603.2c: once for each creature card that leaves.
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    card_leaves_your_graveyard().object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .with_type(CardType::Creature),
                    ),
                ),
                vec![],
                Effect::amass_you("Goblin", 1),
            )
            .with_text("Whenever a creature card leaves your graveyard, amass Goblins 1."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .you_control()
                            .with(Predicate::Subtype(strings(&["Goblin", "Orc"]))),
                    ),
                    Keyword::Menace,
                ),
            )
            .with_text("{1}{B}: Goblins and Orcs you control gain menace until end of turn."),
        )
}
