use crate::ids::HOKORI_DUST_DRINKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Hokori, Dust Drinker: Lands don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player untaps a land they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOKORI_DUST_DRINKER,
        "Hokori, Dust Drinker",
        "{2}{W}{W}",
        &["Spirit"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::permanent().with_type(CardType::Land),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Triggering,
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by(ControllerFilter::TriggeringPlayer)
                        .tapped(true),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Untap(Objects::named("chosen")),
            ]),
        )
        .with_text(
            "At the beginning of each player's upkeep, that player untaps a land they control.",
        ),
    )
}
