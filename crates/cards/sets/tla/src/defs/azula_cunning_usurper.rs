use crate::ids::AZULA_CUNNING_USURPER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Azula, Cunning Usurper: Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
// When Azula enters, target opponent exiles a nontoken creature they control, then they exile a nonland card from their graveyard.
// During your turn, you may cast cards exiled with Azula and you may cast them as though they had flash. Mana of any type can be spent to cast those spells.
pub fn card() -> CardDefinition {
    let exiled_with_azula = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::creature(
        AZULA_CUNNING_USURPER,
        "Azula, Cunning Usurper",
        "{2}{U}{B}{B}",
        &["Human", "Noble", "Rogue"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::firebending(2))
    .with_ability(
        // Rule 607.2a: exiled "with" Azula, for the casting permission.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Target(0),
                    ObjectFilter::creature()
                        .token(false)
                        .controlled_by_target(0),
                    1,
                ).named("chosen"),
                Effect::ExileWithSource(Objects::named("chosen")),
                Effect::choose_objects(
                    PlayerRef::Target(0),
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::TargetPlayer(0))
                        .not_type(CardType::Land),
                    1,
                ).named("picked"),
                Effect::ExileWithSource(Objects::named("picked")),
            ]),
        )
        .with_text("When Azula enters, target opponent exiles a nontoken creature they control, then they exile a nonland card from their graveyard."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: exiled_with_azula(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::CastAsThoughFlash {
            spells: exiled_with_azula(),
        },
    ))
    // Rules 118.14, 609.4b.
    .with_ability(Ability::Static(StaticAbility::AnyManaForSpells {
        spells: exiled_with_azula(),
    }))
}
