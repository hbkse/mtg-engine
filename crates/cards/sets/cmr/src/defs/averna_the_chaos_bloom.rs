use crate::ids::AVERNA_THE_CHAOS_BLOOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Averna, the Chaos Bloom: As you cascade, you may put a land card from among the exiled cards onto the battlefield tapped. (Do this after the last card is exiled but before deciding whether to cast a nonland card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVERNA_THE_CHAOS_BLOOM,
        "Averna, the Chaos Bloom",
        "{G}{U}{R}",
        &["Elemental", "Shaman"],
        4,
        2,
    )
    .legendary()
    // Rule 702.85b.
    .with_ability(Ability::Static(StaticAbility::AsYouCascade(Box::new(
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_exile()
                    .with_type(CardType::Land)
                    .among(Objects::named("exiled")),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        ]),
    ))))
}
