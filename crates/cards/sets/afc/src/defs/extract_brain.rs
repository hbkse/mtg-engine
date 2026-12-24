use crate::ids::EXTRACT_BRAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Extract Brain: Target opponent chooses X cards from their hand. Look at those cards. You may cast a spell from among them without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTRACT_BRAIN, "Extract Brain", "{X}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Target(0),
                filter: ObjectFilter::card_in_hand().controlled_by_target(0),
                count: Amount::X,
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            // Rule 701.20e.
            Effect::LookAt {
                what: Objects::named("chosen"),
                player: PlayerRef::Controller,
            },
            // Rule 608.2g: cast while this resolves.
            Effect::CastAnyNumber {
                what: Objects::named("chosen"),
                free: true,
                play_lands: false,
                spells: None,
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
                max: Some(1),
            },
        ]),
    )
}
