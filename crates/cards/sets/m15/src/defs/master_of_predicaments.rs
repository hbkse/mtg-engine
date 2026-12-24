use crate::ids::MASTER_OF_PREDICAMENTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Master of Predicaments: Flying
// Whenever this creature deals combat damage to a player, choose a card in your hand. That player guesses whether the card's mana value is greater than 4. If the player guessed wrong, you may cast the card without paying its mana cost.
pub fn card() -> CardDefinition {
    // The caster is named, so the cast is the controller's choice however the
    // guess was made.
    let you_may_cast = Effect::CastIfAble {
        less: 0,
        any_mana: false,
        transformed: false,
        face_down: false,
        spell_max_mana_value: None,
        spells: None,
        what: Objects::named("chosen"),
        player: PlayerRef::Controller,
        free: true,
        optional: true,
        exiled_instead_of_graveyard: false,
        cost: None,
    };
    CardDefinition::creature(
        MASTER_OF_PREDICAMENTS,
        "Master of Predicaments",
        "{3}{U}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::guesses(
                    PlayerRef::Triggering,
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::card_in_hand().min_mana_value(5),
                    },
                    you_may_cast,
                    Effect::seq(vec![]),
                ),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, choose a card in your hand. That player guesses whether the card's mana value is greater than 4. If the player guessed wrong, you may cast the card without paying its mana cost."),
    )
}
