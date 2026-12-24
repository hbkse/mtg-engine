use crate::helpers::*;
use crate::ids::WICKERSMITHS_TOOLS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Wickersmith's Tools: Whenever one or more -1/-1 counters are put on a creature, put a charge counter on this artifact.
// {T}: Add one mana of any color.
// {5}, {T}, Sacrifice this artifact: Create X tapped 2/2 colorless Scarecrow artifact creature tokens, where X is the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WICKERSMITHS_TOOLS, "Wickersmith's Tools", "{3}")
        .with_ability(
            Ability::triggered(
                minus_one_counters_put_on_a_creature(),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever one or more -1/-1 counters are put on a creature, put a charge counter on this artifact."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ecc", token_ids::SCARECROW_2_2_COLORLESS),
                    charge_counters(),
                )
                .tokens_tapped(),
            )
            .with_text("{5}, {T}, Sacrifice this artifact: Create X tapped 2/2 colorless Scarecrow artifact creature tokens, where X is the number of charge counters on this artifact."),
        )
}
