# A · Data Sets

[Author-hosted 2006 contents and text](https://www.microsoft.com/en-us/research/wp-content/uploads/2006/01/Bishop-Pattern-Recognition-and-Machine-Learning-2006.pdf#page=20)

## Choose the unit of independence before splitting

A data set does not become a reliable benchmark just because its rows come in files labeled “training” and “test.” Decide what event must be new at deployment: a measurement, a person, a device, a time interval, or an entire environment. If the expected novelty is a new writer, for example, shuffling all individual handwritten digits can put a writer's style on both sides of the split. Fit normalization and representation transforms using the training partition, then apply the frozen transformations to all later partitions.

## Look for structure the data-generating process imposes

The appendix's examples emphasize different constraints. Handwritten images expose nuisance variation in placement and style. The oil-flow example illustrates an inverse problem: measurements reflect material proportions and geometry together; correlated features need not imply the hidden state has as many degrees of freedom as the measurement vector. Old Faithful pairs eruption duration with waiting time, useful for reasoning about clusters without concluding that a plotted grouping proves a particular mechanism. Synthetic problems can supply a known data-generating law as an independent check on classification or regression.

## Worked example: a grouped synthetic evaluation

An illustrative four-device benchmark records 100 measurements from each device over two calibration periods. The model must generalize to a fifth device. An 80/20 random row split can teach and test against all four calibration signatures, so a high test score does not estimate fifth-device performance. Instead, hold out an entire device, rotate the held-out device across runs, and disclose that four devices give only a small basis for generalizing about new ones. Fit any mean/variance scaling on the three training devices within each fold. If the deployment objective changes to future readings from the same devices, a time-based split becomes a better proxy.

## Original practice check

**Question:** A classifier performs better after the train/test split is changed from holding out groups to shuffling rows. Is the model necessarily better? **Answer:** No. It now sees a different assessment problem: repeated observations from familiar groups. Choose the split that mimics the desired novelty and compare models on the same split.
