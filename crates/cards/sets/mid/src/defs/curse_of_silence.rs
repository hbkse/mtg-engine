use crate::ids::CURSE_OF_SILENCE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Silence: Enchant player
// As this Aura enters, choose a card name.
// Spells with the chosen name enchanted player casts cost {2} more to cast.
// Whenever enchanted player casts a spell with the chosen name, you may sacrifice this Aura. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_SILENCE,
        "Curse of Silence",
        "{W}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardName))
    // Rule 601.2f.
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .chosen_name()
            .controlled_by_enchanted_player(),
        amount: 2,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::cast(Who::Any, ObjectFilter::spell().chosen_name())
                    .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(Condition::YouSacrificedThisWay, Effect::draw(1)),
                ])),
            },
        )
        .with_text("Whenever enchanted player casts a spell with the chosen name, you may sacrifice this Aura. If you do, draw a card."),
    )
}
