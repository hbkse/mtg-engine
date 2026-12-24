use crate::helpers::*;
use crate::ids::AKIRI_FEARLESS_VOYAGER;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Akiri, Fearless Voyager: Whenever you attack a player with one or more equipped creatures, draw a card.
// {W}: You may unattach an Equipment from a creature you control. If you do, tap that creature and it gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKIRI_FEARLESS_VOYAGER,
        "Akiri, Fearless Voyager",
        "{1}{R}{W}",
        &["Kor", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(
                Who::You,
                ObjectFilter::creature()
                    .equipped(true)
                    .attacking_player(mtg_engine_core::target::ControllerFilter::Opponent),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you attack a player with one or more equipped creatures, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .subtype("Equipment")
                            .attached_to(creatures_you_control()),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    // The creature the Equipment is attached to.
                    Effect::call("remembered", Objects::Matching(
                        creatures_you_control().with(Predicate::HasAttached(Box::new(
                            ObjectFilter::permanent().among(Objects::named("chosen")),
                        ))),
                    )),
                    Effect::Unattach(Objects::named("chosen")),
                    Effect::Tap(Objects::named("remembered")),
                    Effect::gain_keyword(Objects::named("remembered"), Indestructible),
                ])),
            },
        )
        .with_text("{W}: You may unattach an Equipment from a creature you control. If you do, tap that creature and it gains indestructible until end of turn."),
    )
}
