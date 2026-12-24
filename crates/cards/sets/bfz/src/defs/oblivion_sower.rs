use crate::ids::OBLIVION_SOWER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Oblivion Sower: When you cast this spell, target opponent exiles the top four cards of their library, then you may put any number of land cards that player owns from exile onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OBLIVION_SOWER, "Oblivion Sower", "{6}", &["Eldrazi"], 5, 8)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(4)),
                    }),
                    // Any land card that player owns in exile qualifies.
                    Effect::choose_any_number(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Land)
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    ).named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                    },
                ]),
            )
            .with_text("When you cast this spell, target opponent exiles the top four cards of their library, then you may put any number of land cards that player owns from exile onto the battlefield under your control."),
        )
}
