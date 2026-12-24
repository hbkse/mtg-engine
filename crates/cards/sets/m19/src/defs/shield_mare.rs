use crate::ids::SHIELD_MARE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Shield Mare: This creature can't be blocked by red creatures.
// When this creature enters or becomes the target of a spell or ability an opponent controls, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIELD_MARE, "Shield Mare", "{1}{W}{W}", &["Horse"], 2, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Red)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
                ]),
                vec![],
                Effect::gain_life(3),
            )
            .with_text("When this creature enters or becomes the target of a spell or ability an opponent controls, you gain 3 life."),
        )
}
