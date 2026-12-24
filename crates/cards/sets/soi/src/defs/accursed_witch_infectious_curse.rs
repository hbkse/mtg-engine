use crate::ids::ACCURSED_WITCH_INFECTIOUS_CURSE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Accursed Witch: Spells your opponents cast that target this creature cost {1} less to cast.
// When this creature dies, return it to the battlefield transformed under your control attached to target opponent.
// // Infectious Curse: Enchant player
// Spells you cast that target enchanted player cost {1} less to cast.
// At the beginning of enchanted player's upkeep, that player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    let curse = CardDefinition::aura_enchanting_player(
        ACCURSED_WITCH_INFECTIOUS_CURSE,
        "Infectious Curse",
        "",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_color_indicator(&[Color::Black])
    // Rules 601.2f / 118.7a.
    .with_ability(Ability::Static(StaticAbility::TargetingCostsLess {
        casters: Who::You,
        target: TargetFilter::Player(ControllerFilter::EnchantedPlayer),
        amount: 1,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::EnchantedPlayer),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EnchantedPlayer,
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("At the beginning of enchanted player's upkeep, that player loses 1 life and you gain 1 life."),
    );
    CardDefinition::creature(
        ACCURSED_WITCH_INFECTIOUS_CURSE,
        "Accursed Witch",
        "{3}{B}",
        &["Human", "Shaman"],
        4,
        2,
    )
    // Rules 601.2f / 118.7a: its controller's opponents' spells.
    .with_ability(Ability::Static(StaticAbility::TargetingCostsLess {
        casters: Who::Opponent,
        target: TargetFilter::Object(ObjectFilter::attached_self()),
        amount: 1,
    }))
    // Rules 712.11a / 303.4f / 702.5d: it enters attached to that player.
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::opponent()],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None)
                .attached_to_player(PlayerRef::Target(0)),
        )
        .with_text("When this creature dies, return it to the battlefield transformed under your control attached to target opponent."),
    )
    .with_back_face(curse)
}
